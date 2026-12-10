//! On-disk replica: `key` (32-byte seed, 0600), `site` (32 bytes), `events.bin`
//! (u32-LE length-prefixed event bytes: every held event, canonical and fork evidence, in any
//! order, since loading re-picks the canonical chains the same way), `restoring` while a restore syncs, and `left`
//! (sites this key left). Every write goes to a temp file and is
//! renamed into place, so a crash never leaves a half-written log.

use crate::event::{decode, Id};
use crate::node::{Node, Restore};
use ed25519_dalek::SigningKey;
use serde::{de::DeserializeOwned, Serialize};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// Present (holding the restore time, u64 LE) while a restored identity waits for its history.
const RESTORING: &str = "restoring";
/// Ids of sites this key left (32 bytes each): our chain there lives on in other replicas.
const LEFT: &str = "left";

/// The `left` list, and whether it names `site`.
fn left_list(dir: &Path, site: &Id) -> (Vec<u8>, bool) {
    let left = fs::read(dir.join(LEFT)).unwrap_or_default();
    let named = left.chunks(32).any(|s| s == site);
    (left, named)
}

/// A JSON file of one site in the data folder (`<PREFIX>-<site>.json`): the meetings, the chat addresses.
/// The file is the source of truth; a file that cannot be read gives the default.
pub trait SiteFile: Sized + Serialize + DeserializeOwned + Default {
    const PREFIX: &'static str;

    /// Remember where the file lives (the fields are not saved).
    fn bind(&mut self, dir: PathBuf, site: Id);
    fn site(&self) -> Id;
    fn folder(&self) -> &Path;

    #[must_use]
    fn load(dir: &Path, site: Id) -> Self {
        let mut s: Self = fs::read(path_of::<Self>(dir, &site))
            .ok()
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        s.bind(dir.to_path_buf(), site);
        s
    }

    /// `self` when it is the file of `site`, else the file of `site` loaded in its place.
    fn for_site(&mut self, dir: &Path, site: &Id) -> &mut Self {
        if self.site() != *site {
            *self = Self::load(dir, *site);
        }
        self
    }

    fn save(&self) {
        if self.folder().as_os_str().is_empty() {
            return; // not loaded from a folder (a test)
        }
        let r = serde_json::to_vec(self)
            .map_err(io::Error::other)
            .and_then(|b| {
                fs::create_dir_all(self.folder())?;
                write_atomic(&path_of::<Self>(self.folder(), &self.site()), &b)
            });
        if let Err(e) = r {
            eprintln!("pukaar: could not save {}: {e}", Self::PREFIX);
        }
    }
}

fn path_of<T: SiteFile>(dir: &Path, site: &Id) -> PathBuf {
    dir.join(format!("{}-{}.json", T::PREFIX, hex::encode(site)))
}

fn remove_if_present(path: &Path) -> io::Result<()> {
    match fs::remove_file(path) {
        Err(e) if e.kind() != io::ErrorKind::NotFound => Err(e),
        _ => Ok(()),
    }
}

pub fn write_atomic(path: &Path, data: &[u8]) -> io::Result<()> {
    let tmp = path.with_extension("tmp");
    fs::write(&tmp, data)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&tmp, fs::Permissions::from_mode(0o600))?;
    }
    fs::rename(tmp, path)
}

// ponytail: rewrites the whole log each save (O(n)); append-only file past ~10k events.
pub fn save(node: &Node, dir: &Path) -> io::Result<()> {
    fs::create_dir_all(dir)?;
    write_atomic(&dir.join("key"), &node.key.to_bytes())?;
    write_atomic(&dir.join("site"), &node.store.site)?;
    let total: usize = node.store.held().map(|e| 4 + e.bytes.len()).sum();
    let mut buf = Vec::with_capacity(total);
    for e in node.store.held() {
        buf.extend((e.bytes.len() as u32).to_le_bytes());
        buf.extend(&e.bytes);
    }
    write_atomic(&dir.join("events.bin"), &buf)?;
    let flag = dir.join(RESTORING);
    match &node.restore {
        Some(r) => write_atomic(&flag, &r.since.to_le_bytes()),
        None => remove_if_present(&flag),
    }
}

/// Leave the site on this device: drop the replica (site, events, restore flag) but keep the
/// key, and remember the site so rejoining it waits for our history (see `join_site`).
pub fn leave(dir: &Path, site: &Id) -> io::Result<()> {
    let (mut left, named) = left_list(dir, site);
    if !named {
        left.extend(site);
        write_atomic(&dir.join(LEFT), &left)?;
    }
    // `site` goes first: without it, load() sees no replica even if a later removal fails
    ["site", "events.bin", RESTORING]
        .iter()
        .try_for_each(|f| remove_if_present(&dir.join(f)))
}

/// Join `site`, unless this key left it before: then our chain is already out there and we wait
/// for it like a restore (re-signing seq 0 would fork it).
pub fn join_site(dir: &Path, key: SigningKey, site: Id, now: u64) -> Node {
    if left_list(dir, &site).1 {
        Node::join_restored(key, site, now)
    } else {
        Node::join(key, site)
    }
}

/// The key alone, created on first use, so a member has an identity before joining a site.
pub fn load_or_create_key(dir: &Path) -> io::Result<SigningKey> {
    let p = dir.join("key");
    if let Ok(b) = fs::read(&p) {
        let seed: [u8; 32] = b.try_into().map_err(|_| io::Error::other("bad key file"))?;
        return Ok(SigningKey::from_bytes(&seed));
    }
    fs::create_dir_all(dir)?;
    let k = crate::event::new_key();
    write_atomic(&p, &k.to_bytes())?;
    Ok(k)
}

/// The LEZ account of the key of this device (base58), made with the key if it is not there yet.
/// The user funds it before the first write, so it must show before any site exists.
pub fn account_b58(dir: &Path) -> io::Result<String> {
    let key = load_or_create_key(dir)?;
    Ok(crate::chain::b58(&crate::lezkey::lez_account_id(
        &crate::lezkey::derive_lez_secret(&key.to_bytes()),
    )))
}

pub fn load(dir: &Path) -> io::Result<Option<Node>> {
    let Ok(site) = fs::read(dir.join("site")) else {
        return Ok(None);
    };
    let site: [u8; 32] = site
        .try_into()
        .map_err(|_| io::Error::other("bad site file"))?;
    let key = load_or_create_key(dir)?;
    let restore = fs::read(dir.join(RESTORING))
        .ok()
        .map(|b| Restore::new(b.try_into().map(u64::from_le_bytes).unwrap_or(0)));
    let mut node = Node::join(key, site);
    node.restore = restore;
    let buf = fs::read(dir.join("events.bin")).unwrap_or_default();
    let mut rest = &buf[..];
    while rest.len() >= 4 {
        let n = u32::from_le_bytes(rest[..4].try_into().unwrap()) as usize;
        if rest.len() < 4 + n {
            break; // truncated tail: keep what's whole
        }
        if let Ok(e) = decode(&rest[4..4 + n]) {
            node.store.insert(e);
        }
        rest = &rest[4 + n..];
    }
    Ok(Some(node))
}
