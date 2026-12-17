//! Storage fetchers: they fill the cached copy of what the chain only points to.
//!
//! The `Community` record holds the CID and the SHA-256 of `details.json`, `places.json` and the keyring.
//! A `Member` record holds the same for `profile.json`. `fetch_cycle` downloads each file through
//! the `Store` trait, checks the SHA-256 against the chain value, and fills `Fetched`. A node copies
//! `Fetched` into its own fields (`Node::apply_fetched`). Nothing here runs inside a module call:
//! the module runs `sync_once` on a thread, because Storage can take seconds and the UI gives each
//! call 20 seconds.
//!
//! When Storage cannot reach the node that holds a file, the file is asked for over Delivery
//! (`Wire::BlobReq`) and comes back in chunks (`Wire::BlobChunk`) from any node that holds it. Nobody
//! is trusted: `note_chunk` checks the whole file against the SHA-256 that the chain holds.
//!
//! The keyring is also the member list. The program has no list of members, so `fetch_cycle`
//! gives the (account, Pukaar key) pairs of the keyring to `Chain::set_keyring`, and the chain then
//! gives the truth. An event, a join request and a profile announce also name accounts (`hint`).

use crate::event::{sha256, Key, Location};
use crate::persist;
use crate::profile::{self, About, Announce, MAX_INLINE_PROFILE};
use crate::reducer::Config;
use crate::rpc::{refresh, Rpc, SharedChain};
use crate::showcase::{self, Project};
use crate::sync::{Wire, BLOB_CHUNK, MAX_CHUNKS, MAX_FALLBACK};
use ed25519_dalek::SigningKey;
use pukaar_communities_rules::{Community, Member, Rank};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Where blobs live. `LogosStore` (the module) calls `storage_module`, tests use a fake. Both calls
/// may block for seconds: only a background thread may call them.
pub trait Store: Send + Sync {
    /// Put the bytes in Storage and give back their CID.
    fn upload(&self, bytes: &[u8]) -> Result<String, String>;
    fn download(&self, cid: &str) -> Result<Vec<u8>, String>;
    /// `download` for the write thread: it must not queue behind a transfer of another thread and must
    /// not wait long. The default is `download`, for a store with no such queue.
    fn try_download(&self, cid: &str) -> Result<Vec<u8>, String> {
        self.download(cid)
    }
}

pub const DETAILS_SCHEMA: &str = "pukaar.community.details/1";
pub const PLACES_SCHEMA: &str = "pukaar.community.places/1";
/// A blob over this size is refused, whatever the chain says.
const MAX_BLOB: usize = 1 << 20;

/// Where the file with this CID is kept under the module data dir. None for a CID that could name a
/// path outside `blobs`: a CID comes from a peer.
fn blob_path(dir: &Path, cid: &str) -> Option<PathBuf> {
    (!cid.is_empty() && cid.len() <= 128 && cid.bytes().all(|b| b.is_ascii_alphanumeric()))
        .then(|| dir.join("blobs").join(cid))
}

/// Keep a file on disk for good (0600, whole or not at all). One file per CID, and a file that is there
/// stays. ponytail: nothing prunes `blobs`; each file is at most `MAX_BLOB`. Prune what no pointer names if it grows.
pub fn save_blob(dir: &Path, cid: &str, bytes: &[u8]) -> std::io::Result<()> {
    let path = blob_path(dir, cid).ok_or_else(|| std::io::Error::other("bad CID"))?;
    if path.exists() {
        return Ok(());
    }
    std::fs::create_dir_all(dir.join("blobs"))?;
    persist::write_atomic(&path, bytes)
}

/// The file kept for this CID, if any. The caller checks it against a SHA-256.
#[must_use]
pub fn load_blob(dir: &Path, cid: &str) -> Option<Vec<u8>> {
    std::fs::read(blob_path(dir, cid)?)
        .ok()
        .filter(|b| b.len() <= MAX_BLOB)
}
/// Announces of authors the chain does not list (yet).
pub const MAX_ANNOUNCES: usize = 64;
/// A node answers an announce request with at most this many announces, and not twice within
/// `ANNOUNCE_EVERY`. A node that is still missing some asks again with a list that shows what it holds now.
pub const MAX_ANNOUNCE_ANSWERS: usize = 32;
const ANNOUNCE_EVERY: Duration = Duration::from_secs(5);
const MAX_NAME: usize = 64;
const MAX_ABOUT: usize = 500;
/// Files that one round asks peers for, and how long before the same file is asked for again.
const MAX_ASKED: usize = 8;
const REQ_EVERY: Duration = Duration::from_secs(30);
/// A node answers a file once per `REPLY_EVERY`, and sends at most `MAX_CHUNKS_PER_MIN` chunks a minute.
const REPLY_EVERY: Duration = Duration::from_secs(10);
const MAX_CHUNKS_PER_MIN: usize = 400;
/// Chain read, then fetch, again while the fetch found new accounts.
const ROUNDS: usize = 3;

/// `details.json`: the community settings the old genesis event held.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Details {
    pub schema: String,
    pub name: String,
    pub categories: Vec<String>,
    pub sla_ack_h: u32,
    pub sla_fix_h: u32,
    pub max_open_per_author: u32,
    /// The text of each removal reason, by its SHA-256 in hex. The chain keeps only the hash, so
    /// the admin who revokes puts the text here. A text that does not match its hash is ignored.
    #[serde(default)]
    pub revoke_reasons: BTreeMap<String, String>,
}

impl Details {
    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("json")
    }

    pub fn from_bytes(b: &[u8]) -> Result<Details, String> {
        let d: Details = serde_json::from_slice(b).map_err(|e| format!("bad details.json: {e}"))?;
        if d.schema != DETAILS_SCHEMA {
            return Err(format!("unsupported details schema {}", d.schema));
        }
        Ok(d)
    }

    pub fn config(&self) -> Config {
        Config {
            name: self.name.clone(),
            categories: self.categories.clone(),
            sla_ack_h: self.sla_ack_h,
            sla_fix_h: self.sla_fix_h,
            max_open_per_author: self.max_open_per_author,
        }
    }

    /// The reasons whose text matches the hash they are filed under.
    pub fn reasons(&self) -> BTreeMap<Key, String> {
        let ok = |(h, t): (&String, &String)| {
            Some((
                hex::decode(h)
                    .ok()?
                    .try_into()
                    .ok()
                    .filter(|k: &Key| sha256(t.as_bytes()) == *k)?,
                t.clone(),
            ))
        };
        self.revoke_reasons.iter().filter_map(ok).collect()
    }
}

/// `places.json`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Places {
    pub schema: String,
    pub places: Vec<Location>,
    /// Hidden places: no new report names them, an admin can restore them.
    #[serde(default)]
    pub retired: Vec<Location>,
}

impl Places {
    pub fn new(places: Vec<Location>) -> Places {
        Places {
            schema: PLACES_SCHEMA.into(),
            places,
            retired: Vec::new(),
        }
    }

    pub fn to_bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).expect("json")
    }

    pub fn from_bytes(b: &[u8]) -> Result<Places, String> {
        let p: Places = serde_json::from_slice(b).map_err(|e| format!("bad places.json: {e}"))?;
        if p.schema != PLACES_SCHEMA {
            return Err(format!("unsupported places schema {}", p.schema));
        }
        Ok(p)
    }
}

/// The newest showcase that we read of one member.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Shown {
    /// The Pukaar key of the author (the chain `Member.pukaar_key`).
    pub author: Key,
    pub version: u64,
    pub projects: Vec<Project>,
}

/// The chunks of one file that arrived so far.
struct Partial {
    total: u16,
    got: BTreeMap<u16, Vec<u8>>,
    bytes: usize,
}

/// What the fetchers learned. `None` or empty until Storage delivered.
pub struct Fetched {
    /// Grows when `config`, `places`, `names` or `reasons` change: a node copies them on a new number.
    pub version: u64,
    pub config: Option<Config>,
    pub places: Option<Vec<Location>>,
    /// The places that an admin hid (the `retired` list of places.json).
    pub retired: Vec<Location>,
    /// The display name of each member, by Pukaar key.
    pub names: BTreeMap<Key, String>,
    /// The bio, the experience and the links of each member, by Pukaar key.
    pub about: BTreeMap<Key, About>,
    /// Staff members whose name carries the signature of an admin (O5).
    pub signed: BTreeSet<Key>,
    /// The removal reasons, by SHA-256 of the text.
    pub reasons: BTreeMap<Key, String>,
    /// The showcase of each active member, by LEZ account.
    pub showcase: BTreeMap<Key, Shown>,
    /// How many files of the chain records have not arrived (or did not match) yet.
    pub pending: usize,
    pub error: Option<String>,
    /// Our community keys, from the keyring. Empty when we are not in it.
    community_keys: BTreeMap<u64, Key>,
    announces: BTreeMap<Key, Announce>,
    /// Where `announces` are saved after each change (`persist_in`).
    announces_file: Option<PathBuf>,
    /// The showcase announces, by author: the same rules as `announces`, in a map and a file of their own.
    showcase_announces: BTreeMap<Key, Announce>,
    showcase_file: Option<PathBuf>,
    showcase_at: Option<Instant>,
    /// When we answered an announce request last, and how long before the next answer. Tests make it short.
    announce_at: Option<Instant>,
    pub announce_every: Duration,
    /// Blobs by CID. Every use checks the SHA-256 again, so a lying pointer cannot reuse a blob.
    cache: HashMap<String, Vec<u8>>,
    /// The module data dir: `cache` is also kept in its `blobs` folder, so a restart (or a Storage node
    /// that lost the file) does not lose a file that we held. None in a test that runs in memory.
    blobs: Option<PathBuf>,
    /// The newest files that we uploaded: kept in `cache` before the chain points to them, so that we
    /// can answer a `BlobReq` for them.
    recent: Vec<String>,
    /// CIDs whose last download failed: they go last in the next round.
    failed: BTreeSet<String>,
    busy: bool,
    /// Files that we asked peers for: CID -> (SHA-256 from the chain, when we asked last). Only these
    /// are accepted as chunks, and only with this SHA-256.
    asked: HashMap<String, (Key, Instant)>,
    parts: HashMap<String, Partial>,
    /// Wire messages for the module to put on the community channel (`BlobReq`).
    pub out: Vec<Wire>,
    /// How long before we ask again for the same file. Tests make it short.
    pub req_every: Duration,
    /// When we answered a file last, and the chunks sent in the current minute.
    replied: HashMap<String, Instant>,
    minute: Option<(Instant, usize)>,
}

impl Default for Fetched {
    fn default() -> Self {
        Fetched {
            version: 0,
            config: None,
            places: None,
            retired: vec![],
            names: BTreeMap::new(),
            about: BTreeMap::new(),
            signed: BTreeSet::new(),
            reasons: BTreeMap::new(),
            showcase: BTreeMap::new(),
            pending: 0,
            error: None,
            community_keys: BTreeMap::new(),
            announces: BTreeMap::new(),
            announces_file: None,
            showcase_announces: BTreeMap::new(),
            showcase_file: None,
            showcase_at: None,
            announce_at: None,
            announce_every: ANNOUNCE_EVERY,
            cache: HashMap::new(),
            blobs: None,
            recent: vec![],
            failed: BTreeSet::new(),
            busy: false,
            asked: HashMap::new(),
            parts: HashMap::new(),
            out: vec![],
            req_every: REQ_EVERY,
            replied: HashMap::new(),
            minute: None,
        }
    }
}

pub type SharedFetched = Arc<Mutex<Fetched>>;

impl Fetched {
    pub fn shared() -> SharedFetched {
        Arc::new(Mutex::new(Fetched::default()))
    }

    /// Keep the announce when its signature holds and its version is the highest for that author.
    /// The caller checked the community. True when it was kept.
    pub fn note_announce(&mut self, a: Announce) -> bool {
        let kept = a.verify().is_ok() && keep_newest(&mut self.announces, a);
        if kept {
            save_announces(&self.announces_file, &self.announces);
        }
        kept
    }

    /// `note_announce` for a showcase announce. The caller checked the community and that the author is an active member.
    pub fn note_showcase(&mut self, a: Announce) -> bool {
        let kept = a.verify_in(showcase::ANNOUNCE_DOMAIN).is_ok()
            && keep_newest(&mut self.showcase_announces, a);
        if kept {
            save_announces(&self.showcase_file, &self.showcase_announces);
        }
        kept
    }

    /// (author, version) of every kept showcase announce: what `Wire::ShowcaseReq` carries.
    pub fn showcase_list(&self) -> Vec<(Key, u64)> {
        self.showcase_announces
            .values()
            .map(|a| (a.author, a.version))
            .collect()
    }

    /// `answer_announces` for a `Wire::ShowcaseReq`, with its own interval.
    pub fn answer_showcase(&mut self, theirs: &[(Key, u64)]) -> Vec<Wire> {
        if self
            .showcase_at
            .is_some_and(|t| t.elapsed() < self.announce_every)
        {
            return vec![];
        }
        let newer: Vec<Wire> = newer(&self.showcase_announces, theirs)
            .map(Wire::ShowcaseAnnounce)
            .collect();
        if !newer.is_empty() {
            self.showcase_at = Some(Instant::now());
        }
        newer
    }

    /// The newest showcase announce of this Pukaar key.
    pub fn showcase_announce_of(&self, author: &Key) -> Option<Announce> {
        self.showcase_announces.get(author).cloned()
    }

    /// The module data dir, where the blobs are kept (None in a test that runs in memory).
    pub fn dir(&self) -> Option<&Path> {
        self.blobs.as_deref()
    }

    /// (author, version) of every kept announce: what `Wire::AnnounceReq` tells the peers that we hold.
    pub fn announce_list(&self) -> Vec<(Key, u64)> {
        self.announces
            .values()
            .map(|a| (a.author, a.version))
            .collect()
    }

    /// The announces that we hold and `theirs` (a peer's `announce_list`) lacks or holds an older version of:
    /// at most `MAX_ANNOUNCE_ANSWERS`, and nothing within `announce_every` of the last answer, so a flood of
    /// requests gets few answers. The receiver checks each announce like any other (`note_announce`).
    pub fn answer_announces(&mut self, theirs: &[(Key, u64)]) -> Vec<Wire> {
        if self
            .announce_at
            .is_some_and(|t| t.elapsed() < self.announce_every)
        {
            return vec![];
        }
        let newer: Vec<Wire> = newer(&self.announces, theirs)
            .map(Wire::ProfileAnnounce)
            .collect();
        if !newer.is_empty() {
            self.announce_at = Some(Instant::now());
        }
        newer
    }

    /// Keep the announces in `dir` (one file per community, like the known accounts of the chain cache) and load
    /// what an earlier run kept. The files that we hold are kept in `dir` too (`insert`). A restart then does not lose an edit that no admin batch sent yet. The file
    /// is only a cache: each announce is checked again as it loads, and a damaged file is ignored.
    pub fn persist_in(&mut self, dir: &Path, community: &Key) {
        self.blobs = Some(dir.to_path_buf());
        let file = dir.join(format!("announces-{}", hex::encode(community)));
        let kept: Vec<Announce> = std::fs::read(&file)
            .ok()
            .and_then(|b| postcard::from_bytes(&b).ok())
            .unwrap_or_default();
        for a in kept.into_iter().filter(|a| a.community == *community) {
            self.note_announce(a);
        }
        self.announces_file = Some(file);
        let file = dir.join(format!("showcase-announces-{}", hex::encode(community)));
        let kept: Vec<Announce> = std::fs::read(&file)
            .ok()
            .and_then(|b| postcard::from_bytes(&b).ok())
            .unwrap_or_default();
        for a in kept.into_iter().filter(|a| a.community == *community) {
            self.note_showcase(a);
        }
        self.showcase_file = Some(file);
    }

    /// Keep an announce together with the profile file that came with it (`Wire::ProfileBlob`), so no
    /// download is needed. The file must hash to the announced SHA-256 and the announce must verify and
    /// be kept (the newest version of its author), or already be the one that we hold. True when the
    /// file was new. A repeat is ignored.
    pub fn note_blob(&mut self, a: Announce, file: Vec<u8>) -> bool {
        if file.len() > MAX_INLINE_PROFILE
            || sha256(&file) != a.sha256
            || self.cache.contains_key(&a.cid)
        {
            return false;
        }
        let known = self
            .announces
            .get(&a.author)
            .is_some_and(|k| k.cid == a.cid && k.sha256 == a.sha256);
        if !known && !self.note_announce(a.clone()) {
            return false;
        }
        self.insert(a.cid, file);
        true
    }

    /// Put a file in the cache and on disk. The caller checked the bytes (our own upload, or the chain SHA-256).
    fn insert(&mut self, cid: String, bytes: Vec<u8>) {
        if let Some(dir) = &self.blobs {
            if let Err(e) = save_blob(dir, &cid, &bytes) {
                eprintln!("pukaar: could not keep {cid} on disk: {e}");
            }
        }
        self.cache.insert(cid, bytes);
    }

    /// The file of the disk copy, when its SHA-256 is `sha`. A copy that does not match is removed.
    fn on_disk(&self, cid: &str, sha: &[u8; 32]) -> Option<Vec<u8>> {
        let dir = self.blobs.as_deref()?;
        let b = load_blob(dir, cid)?;
        if sha256(&b) == *sha {
            return Some(b);
        }
        let _ = blob_path(dir, cid).map(std::fs::remove_file);
        None
    }

    /// True when the file is in the cache, after reading it back from disk if that is where it was.
    fn warm(&mut self, cid: &str, sha: &[u8; 32]) -> bool {
        self.cache.contains_key(cid)
            || self
                .on_disk(cid, sha)
                .map(|b| self.cache.insert(cid.to_string(), b))
                .is_some()
    }

    /// A blob that we hold already (in memory, else on disk), when its SHA-256 is `sha`. It never
    /// touches the network: the write thread reads here before it asks Storage, and `answer` serves from here.
    pub fn cached(&self, cid: &str, sha: &[u8; 32]) -> Option<Vec<u8>> {
        self.cache
            .get(cid)
            .filter(|b| b.len() <= MAX_BLOB && sha256(b) == *sha)
            .cloned()
            .or_else(|| self.on_disk(cid, sha))
    }

    /// Keep a file that we just uploaded or downloaded, so that we can serve it (`answer`). The last
    /// `MAX_ASKED` stay in the cache until the chain points to them.
    pub fn put(&mut self, cid: &str, bytes: &[u8]) {
        if bytes.len() > MAX_BLOB {
            return;
        }
        self.insert(cid.to_string(), bytes.to_vec());
        self.recent.retain(|c| c != cid);
        self.recent.push(cid.to_string());
        if self.recent.len() > MAX_ASKED {
            let old = self.recent.remove(0);
            self.cache.remove(&old);
        }
    }

    /// Ask the peers for a file, unless we asked lately.
    fn ask(&mut self, cid: &str, sha: &[u8; 32]) {
        if self
            .asked
            .get(cid)
            .is_some_and(|(_, at)| at.elapsed() < self.req_every)
        {
            return;
        }
        self.asked.insert(cid.to_string(), (*sha, Instant::now()));
        self.parts.remove(cid); // a new attempt starts clean
        self.out.push(Wire::BlobReq {
            cid: cid.to_string(),
            sha256: *sha,
        });
    }

    /// The chunks of a file that a peer asked for, when we hold it with that SHA-256. Nothing when we
    /// do not hold it, when it is too big, when we answered it less than `REPLY_EVERY` ago, or when the
    /// chunks of this minute are used up: a peer cannot make us send a lot.
    pub fn answer(&mut self, cid: &str, sha: &[u8; 32]) -> Vec<Wire> {
        let Some(b) = self
            .cached(cid, sha)
            .filter(|b| !b.is_empty() && b.len() <= MAX_FALLBACK)
        else {
            return vec![];
        };
        self.replied.retain(|_, t| t.elapsed() < REPLY_EVERY);
        let n = b.len().div_ceil(BLOB_CHUNK);
        let (since, sent) = self.minute.get_or_insert((Instant::now(), 0));
        if since.elapsed() >= Duration::from_secs(60) {
            (*since, *sent) = (Instant::now(), 0);
        }
        if self.replied.contains_key(cid) || *sent + n > MAX_CHUNKS_PER_MIN {
            return vec![];
        }
        *sent += n;
        self.replied.insert(cid.to_string(), Instant::now());
        b.chunks(BLOB_CHUNK)
            .enumerate()
            .map(|(i, c)| Wire::BlobChunk {
                cid: cid.to_string(),
                sha256: *sha,
                index: i as u16,
                total: n as u16,
                bytes: c.to_vec(),
            })
            .collect()
    }

    /// Keep a chunk of a file that we asked for. When the last one arrives and the whole file hashes to
    /// the SHA-256 that we asked with, it goes in the cache and the next round uses it without Storage.
    /// A chunk that we did not ask for, with another SHA-256, of a file that we hold, a repeat, an odd
    /// size or a file over `MAX_FALLBACK` is ignored. True when the file is complete.
    // ponytail: a peer that sends a bad chunk for a file that we asked for spoils that attempt (the file
    // fails the hash and the next request starts again). Count chunks per sender if that bites.
    pub fn note_chunk(
        &mut self,
        cid: &str,
        sha: &[u8; 32],
        index: u16,
        total: u16,
        bytes: &[u8],
    ) -> bool {
        let asked = self.asked.get(cid).is_some_and(|(s, _)| s == sha);
        if !asked
            || self.cache.contains_key(cid)
            || index >= total
            || usize::from(total) > MAX_CHUNKS
            || bytes.is_empty()
            || bytes.len() > BLOB_CHUNK
        {
            return false;
        }
        // The newest `total` wins, so a spoiled start does not block the honest chunks.
        if self.parts.get(cid).is_some_and(|p| p.total != total) {
            self.parts.remove(cid);
        }
        let p = self
            .parts
            .entry(cid.to_string())
            .or_insert_with(|| Partial {
                total,
                got: BTreeMap::new(),
                bytes: 0,
            });
        if p.got.contains_key(&index) {
            return false;
        }
        if p.bytes + bytes.len() > MAX_FALLBACK {
            self.parts.remove(cid); // over the largest file: start again
            return false;
        }
        p.bytes += bytes.len();
        p.got.insert(index, bytes.to_vec());
        if p.got.len() < usize::from(total) {
            return false;
        }
        let file: Vec<u8> = self
            .parts
            .remove(cid)
            .into_iter()
            .flat_map(|p| p.got.into_values().flatten())
            .collect();
        if sha256(&file) != *sha {
            return false;
        }
        self.insert(cid.to_string(), file);
        self.asked.remove(cid);
        true
    }

    /// The newest announce that we kept for this Pukaar key.
    pub fn announce_of(&self, author: &Key) -> Option<Announce> {
        self.announces.get(author).cloned()
    }

    /// Every kept announce: the admin batch refreshes the pointers of the members that are behind.
    pub fn announces(&self) -> Vec<Announce> {
        self.announces.values().cloned().collect()
    }

    /// Our community keys by epoch (empty when we are not in the keyring).
    pub fn community_keys(&self) -> BTreeMap<u64, Key> {
        self.community_keys.clone()
    }

    /// `community_info.storage`.
    pub fn status_json(&self) -> serde_json::Value {
        serde_json::json!({ "pending": self.pending, "error": self.error })
    }
}

/// Keep `a` when it is the newest of its author and a slot is free.
// ponytail: 64 slots, no eviction. A flood of signed announces from throwaway keys can fill them,
// then a new member's announce waits for the chain pointer. Evict the oldest if that bites.
fn keep_newest(map: &mut BTreeMap<Key, Announce>, a: Announce) -> bool {
    match map.get(&a.author) {
        Some(old) if old.version >= a.version => false,
        None if map.len() >= MAX_ANNOUNCES => false,
        _ => {
            map.insert(a.author, a);
            true
        }
    }
}

/// The announces that `theirs` lacks or holds an older version of, at most `MAX_ANNOUNCE_ANSWERS`.
fn newer<'a>(
    map: &'a BTreeMap<Key, Announce>,
    theirs: &'a [(Key, u64)],
) -> impl Iterator<Item = Announce> + 'a {
    map.values()
        .filter(|a| {
            !theirs
                .iter()
                .any(|(k, v)| *k == a.author && *v >= a.version)
        })
        .take(MAX_ANNOUNCE_ANSWERS)
        .cloned()
}

fn save_announces(file: &Option<PathBuf>, map: &BTreeMap<Key, Announce>) {
    let Some(file) = file else { return };
    let bytes = postcard::to_allocvec(&map.values().collect::<Vec<_>>()).expect("postcard encode");
    let dir = file.parent().map_or(Ok(()), std::fs::create_dir_all);
    if let Err(e) = dir.and_then(|()| persist::write_atomic(file, &bytes)) {
        eprintln!("pukaar: could not save the announces: {e}");
    }
}

/// The SHA-256 of a cover, from its hex.
fn image_sha(i: &showcase::Image) -> Option<Key> {
    hex::decode(&i.sha256).ok()?.try_into().ok()
}

/// Read the chain, then fetch, and repeat while the fetch found new accounts (the keyring gives the
/// accounts, the next chain read gives their records, then the profiles can be read).
pub fn sync_once(
    rpc: &dyn Rpc,
    store: &dyn Store,
    chain: &SharedChain,
    fx: &SharedFetched,
    me: &SigningKey,
) {
    for _ in 0..ROUNDS {
        refresh(chain, rpc);
        if !fetch_cycle(store, chain, fx, me) {
            break;
        }
    }
}

/// One round over the cached chain state. True when it learned accounts that the chain has not read
/// yet. A second round returns false at once: only one runs at a time.
pub fn fetch_cycle(
    store: &dyn Store,
    chain: &SharedChain,
    fx: &SharedFetched,
    me: &SigningKey,
) -> bool {
    if std::mem::replace(&mut fx.lock().unwrap().busy, true) {
        return false;
    }
    let grew = cycle(store, chain, fx, me);
    fx.lock().unwrap().busy = false;
    grew
}

fn account(hex_id: &str) -> Option<Key> {
    hex::decode(hex_id).ok()?.try_into().ok()
}

/// A display name from a profile: trimmed, capped, and no control characters.
fn clean(name: &str) -> String {
    name.chars()
        .filter(|c| !c.is_control())
        .take(MAX_NAME)
        .collect::<String>()
        .trim()
        .to_string()
}

/// A bio or an experience text: capped, no control characters except a new line.
fn clean_about(text: &str) -> String {
    text.chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .take(MAX_ABOUT)
        .collect::<String>()
        .trim()
        .to_string()
}

/// The links that do not pass `profile::social` are dropped: a peer wrote them, so nothing is trusted.
fn about_of(b: &profile::Body) -> About {
    let socials = b
        .socials
        .iter()
        .filter_map(|(l, u)| profile::social(l, u).ok())
        .take(profile::MAX_SOCIALS)
        .collect();
    About {
        bio: clean_about(&b.bio),
        experience: clean_about(&b.experience),
        socials,
        private: b.private,
    }
}

/// Steward or above, super admins included.
pub fn is_staff(community: &Community, m: &Member) -> bool {
    community.is_super(&m.user) || Rank::from(m.role) >= Rank::Steward
}

/// An announce moves the pointer of a member when readers would accept the file: a resident's own, or an
/// admin's own (an admin who names themselves is an admin too, O5). A steward's own file needs the signature
/// of an admin, so a steward's announce does not count.
pub fn takes_announce(community: &Community, m: &Member) -> bool {
    !is_staff(community, m) || community.is_super(&m.user) || Rank::from(m.role) >= Rank::Admin
}

/// The reader error for a staff profile that no admin signed (O5). It is no storage fault.
const NOT_BY_ADMIN: &str = "a staff name needs the signature of an admin";

/// O5: a resident signs their own profile. A staff profile needs the signature of an admin (an admin
/// who names themselves is an admin too). `admins` are the Pukaar keys of the active admins.
fn read_profile(
    bytes: &[u8],
    community: &Community,
    m: &Member,
    version: u64,
    me: &SigningKey,
    keys: &BTreeMap<u64, Key>,
    admins: &BTreeSet<Key>,
) -> Result<profile::Body, String> {
    let e = profile::from_bytes(bytes)?;
    let author = account(&e.pukaar_key);
    let own = author == Some(m.pukaar_key) && !is_staff(community, m);
    if e.community_id != hex::encode(community.community_id) || e.user != hex::encode(m.user) {
        return Err("the file belongs to someone else".into());
    }
    if !own && !author.is_some_and(|a| admins.contains(&a)) {
        return Err(if is_staff(community, m) {
            NOT_BY_ADMIN
        } else {
            "the file belongs to someone else"
        }
        .into());
    }
    if e.version != version {
        return Err("the version differs from the pointer".into());
    }
    profile::open(&e, me, keys)
}

fn cycle(store: &dyn Store, chain: &SharedChain, fx: &SharedFetched, me: &SigningKey) -> bool {
    let (Some(community), members) = chain.lock().unwrap().snapshot() else {
        return false;
    };
    let community_hex = hex::encode(community.community_id);
    let announces = fx.lock().unwrap().announces.clone();
    // The newest profile of a member: the announce when its version is higher than the chain pointer.
    // A staff profile counts only with the signature of an admin (O5): a steward's own announce is not used.
    let pointer = |m: &Member| match announces.get(&m.pukaar_key) {
        Some(a) if a.version > m.profile_version && takes_announce(&community, m) => {
            (a.cid.clone(), a.sha256, a.version)
        }
        _ => (m.profile_cid.clone(), m.profile_sha256, m.profile_version),
    };
    let strangers: Vec<&Announce> = announces
        .values()
        .filter(|a| !members.iter().any(|m| m.pukaar_key == a.author))
        .collect();
    let active = |m: &Member| {
        m.status == pukaar_communities_rules::MemberStatus::Active && m.revoked.is_none()
    };
    // A showcase counts only from an active member whose chain key signed the announce. Its covers are read too.
    let (shows, held) = {
        let f = fx.lock().unwrap();
        (f.showcase_announces.clone(), f.showcase.clone())
    };
    let showcases: Vec<(&Member, &Announce)> = members
        .iter()
        .filter(|m| active(m))
        .filter_map(|m| Some((m, shows.get(&m.pukaar_key)?)))
        .collect();
    let covers: Vec<(String, Key)> = held
        .iter()
        .filter(|(u, s)| {
            showcases
                .iter()
                .any(|(m, _)| m.user == **u && m.pukaar_key == s.author)
        })
        .flat_map(|(_, s)| {
            s.projects
                .iter()
                .filter_map(|p| p.image.as_ref())
                .filter_map(|i| Some((i.cid.clone(), image_sha(i)?)))
        })
        .collect();
    let mut want = vec![
        (community.keyring_cid.clone(), community.keyring_sha256),
        (community.details_cid.clone(), community.details_sha256),
        (community.places_cid.clone(), community.places_sha256),
    ];
    want.extend(members.iter().map(pointer).map(|(c, s, _)| (c, s)));
    want.extend(strangers.iter().map(|a| (a.cid.clone(), a.sha256)));
    want.extend(showcases.iter().map(|(_, a)| (a.cid.clone(), a.sha256)));
    want.extend(covers);
    want.retain(|(cid, _)| !cid.is_empty());
    {
        let f = fx.lock().unwrap();
        want.sort_by_key(|(cid, _)| f.failed.contains(cid)); // stable: the failed ones go last
    }

    let mut errors: Vec<String> = Vec::new();
    // Download what is missing. A failed download ends the round, so a dead Storage costs one wait.
    // The files that are still missing are then asked for over Delivery (once per `req_every` each).
    let mut storage_failed = false;
    for (cid, sha) in &want {
        if fx.lock().unwrap().warm(cid, sha) {
            continue;
        }
        match store.download(cid) {
            Ok(b) => {
                let mut f = fx.lock().unwrap();
                f.failed.remove(cid);
                if sha256(&b) == *sha {
                    f.insert(cid.clone(), b);
                } else {
                    f.cache.insert(cid.clone(), b); // `get` below reports it
                }
            }
            Err(e) => {
                fx.lock().unwrap().failed.insert(cid.clone());
                errors.push(format!("storage: {e}"));
                storage_failed = true;
                break;
            }
        }
    }
    if storage_failed {
        let mut f = fx.lock().unwrap();
        let due: Vec<_> = want
            .iter()
            .filter(|(c, _)| {
                !f.cache.contains_key(c)
                    && f.asked
                        .get(c)
                        .is_none_or(|(_, at)| at.elapsed() >= f.req_every)
            })
            .take(MAX_ASKED)
            .cloned()
            .collect();
        for (cid, sha) in due {
            f.ask(&cid, &sha);
        }
    }

    // From here on only cached bytes: no network. `get` checks the chain SHA-256 every time.
    let mut f = fx.lock().unwrap();
    let mut pending = 0;
    let mut get = |f: &mut Fetched, cid: &str, sha: &[u8; 32]| -> Option<Vec<u8>> {
        let b = f.cache.get(cid)?;
        if b.len() <= MAX_BLOB && sha256(b) == *sha {
            return Some(b.clone());
        }
        errors.push(format!(
            "storage: {cid} does not match the SHA-256 on the chain"
        ));
        f.cache.remove(cid);
        None
    };
    let mut grew = false;
    let files: Vec<Option<Vec<u8>>> = want
        .iter()
        .map(|(cid, sha)| get(&mut f, cid, sha))
        .collect();
    pending += files.iter().filter(|b| b.is_none()).count();
    let by_cid: HashMap<&str, &Vec<u8>> = want
        .iter()
        .zip(&files)
        .filter_map(|((c, _), b)| Some((c.as_str(), b.as_ref()?)))
        .collect();
    let file = |cid: &str| by_cid.get(cid).map(|b| b.as_slice());

    // The keyring: our community keys, and the accounts to read.
    let mut community_keys = std::mem::take(&mut f.community_keys);
    if let Some(bytes) = file(&community.keyring_cid) {
        let ring = profile::keyring_from_bytes(bytes).and_then(|r| {
            if r.community_id != community_hex || r.epoch != community.key_epoch {
                return Err("the keyring is for another community or epoch".to_string());
            }
            Ok(r)
        });
        match ring {
            Ok(r) => {
                match profile::entries(&r) {
                    Ok(entries) => grew |= chain.lock().unwrap().set_keyring(&entries),
                    Err(e) => errors.push(format!("keyring: {e}")),
                }
                // Not in the keyring (waiting for approval, or removed): no community key, and no storage fault.
                community_keys = profile::open_keyring(&r, me).unwrap_or_else(|e| {
                    if !profile::is_no_access(&e) {
                        errors.push(format!("keyring: {e}"));
                    }
                    BTreeMap::new()
                });
            }
            Err(e) => errors.push(format!("keyring: {e}")),
        }
    }

    let details = file(&community.details_cid).map(Details::from_bytes);
    let places = file(&community.places_cid).map(Places::from_bytes);
    let (mut config, mut reasons) = (f.config.clone(), f.reasons.clone());
    match details {
        Some(Ok(d)) => (config, reasons) = (Some(d.config()), d.reasons()),
        Some(Err(e)) => errors.push(e),
        None => {}
    }
    let (mut place_list, mut retired) = (f.places.clone(), f.retired.clone());
    match places {
        Some(Ok(p)) => (place_list, retired) = (Some(p.places), p.retired),
        Some(Err(e)) => errors.push(e),
        None => {}
    }

    let mut names = f.names.clone(); // a name stays when its newer file has not arrived
    let mut about = f.about.clone();
    let mut signed = f.signed.clone();
    let admins: BTreeSet<Key> = members
        .iter()
        .filter(|m| active(m) && (community.is_super(&m.user) || Rank::from(m.role) >= Rank::Admin))
        .map(|m| m.pukaar_key)
        .collect();
    for m in &members {
        let (cid, _, version) = pointer(m);
        let Some(bytes) = file(&cid) else { continue };
        match read_profile(bytes, &community, m, version, me, &community_keys, &admins) {
            Ok(b) => {
                names.insert(m.pukaar_key, clean(&b.display_name));
                about.insert(m.pukaar_key, about_of(&b));
                if is_staff(&community, m) {
                    signed.insert(m.pukaar_key);
                } else {
                    signed.remove(&m.pukaar_key);
                }
            }
            // A promoted member's own name stops counting: no name until an admin signs one.
            Err(e) if e == NOT_BY_ADMIN => {
                names.remove(&m.pukaar_key);
                about.remove(&m.pukaar_key);
                signed.remove(&m.pukaar_key);
            }
            Err(e) if community_keys.is_empty() && profile::is_no_access(&e) => {} // we hold no community key: expected
            Err(e) => errors.push(format!(
                "profile {}: {e}",
                crate::node::fingerprint(&m.pukaar_key)
            )),
        }
    }
    // An announce of an author the chain does not list: the file names the account to read.
    for a in &strangers {
        let Some(e) = file(&a.cid).and_then(|b| profile::from_bytes(b).ok()) else {
            continue;
        };
        let genuine = e.community_id == community_hex
            && e.pukaar_key == hex::encode(a.author)
            && e.version == a.version
            && profile::verify(&e).is_ok();
        if let Some(user) = account(&e.user).filter(|_| genuine) {
            grew |= chain.lock().unwrap().hint(user, Some(&a.author));
        }
        // A joiner that waits for approval: show the name if our key can open the profile.
        if genuine {
            if let Ok(body) = profile::open(&e, me, &community_keys) {
                names.insert(a.author, clean(&body.display_name));
                about.insert(a.author, about_of(&body));
            }
        }
    }

    // The showcase of each member: the file must name the member, carry its chain key and the announced version.
    let mut shown: BTreeMap<Key, Shown> = BTreeMap::new();
    for (m, a) in &showcases {
        // The older one stays until a newer file arrives that holds up.
        if let Some(old) = f.showcase.get(&m.user).filter(|s| s.author == m.pukaar_key) {
            shown.insert(m.user, old.clone());
        }
        let Some(bytes) = file(&a.cid) else { continue };
        let read = showcase::from_bytes(bytes).and_then(|e| {
            if e.community_id != community_hex
                || e.user != hex::encode(m.user)
                || e.pukaar_key != hex::encode(m.pukaar_key)
                || e.version != a.version
            {
                return Err("the file does not match its announce".to_string());
            }
            showcase::open(&e, &community_keys)
        });
        match read {
            Ok(b) => {
                // New covers: the next round downloads them.
                grew |= b
                    .projects
                    .iter()
                    .filter_map(|p| p.image.as_ref())
                    .any(|i| !want.iter().any(|(c, _)| *c == i.cid));
                shown.insert(
                    m.user,
                    Shown {
                        author: m.pukaar_key,
                        version: a.version,
                        projects: b.projects,
                    },
                );
            }
            Err(e) if community_keys.is_empty() && profile::is_no_access(&e) => {}
            Err(e) => errors.push(format!(
                "showcase {}: {e}",
                crate::node::fingerprint(&m.pukaar_key)
            )),
        }
    }

    // Keep only what the records still point to.
    let keep: BTreeSet<&str> = want.iter().map(|(c, _)| c.as_str()).collect();
    f.recent.retain(|c| !keep.contains(c.as_str())); // the chain points to it now: `keep` rules
    let recent = f.recent.clone();
    f.cache
        .retain(|c, _| keep.contains(c.as_str()) || recent.contains(c));
    f.asked.retain(|c, _| keep.contains(c.as_str()));
    f.parts.retain(|c, _| keep.contains(c.as_str()));
    f.community_keys = community_keys;
    f.pending = pending;
    f.error = errors.into_iter().next();
    if (
        f.config.as_ref(),
        f.places.as_ref(),
        &f.retired,
        &f.names,
        &f.about,
        &f.reasons,
        &f.signed,
        &f.showcase,
    ) != (
        config.as_ref(),
        place_list.as_ref(),
        &retired,
        &names,
        &about,
        &reasons,
        &signed,
        &shown,
    ) {
        (
            f.config, f.places, f.retired, f.names, f.about, f.reasons, f.signed, f.showcase,
        ) = (
            config, place_list, retired, names, about, reasons, signed, shown,
        );
        f.version += 1;
    }
    grew
}
