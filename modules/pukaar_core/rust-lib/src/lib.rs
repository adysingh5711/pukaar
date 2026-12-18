//! Logos glue for Pukaar. The trait below IS the module's API (the builder
//! derives the .lidl from it). All rules live in ./logic (pukaar_logic, a
//! standalone plain-`cargo test`-able crate nested under this one so
//! logos-module-builder's `cp -r <codegen.rust.crate>` staging sees it — see
//! rust-lib/Cargo.toml); this file only moves bytes between that crate, the
//! disk and Delivery.

mod chat;
mod endpoint;
mod storage;
mod wallet;

use endpoint::{pinned, program_id, rpc_url, Gate};
use pukaar_logic::chatbook::ChatBook;
use pukaar_logic::event::{sha256, Body, Event, Key, SigningKey};
use pukaar_logic::fetch::{sync_once, Fetched, Store as _};
use pukaar_logic::identity;
use pukaar_logic::lezkey::{derive_lez_secret, lez_account_id, lez_initial_key_hex};
use pukaar_logic::meet::{check_lead_min, check_len_ms, Act, Meetings};
use pukaar_logic::node::{action_body, parse_id, Node};
use pukaar_logic::ops::{self, Place, SuperKind};
use pukaar_logic::persist::{self, CommunityFile as _};
use pukaar_logic::profile;
use pukaar_logic::queue::{self, Queue, SharedQueue};
use pukaar_logic::reducer::Rank;
use pukaar_logic::rpc::{Chain, HttpRpc};
use pukaar_logic::store::Accept;
use pukaar_logic::sync::{
    heads_msg, lost_node, send_queue, should_answer, to_resend, to_resend_own, SendError, Wire,
    WriteKind, DELIVERY_CFG,
};
use pukaar_logic::writes;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;
// Mutex comes from the generated scaffold below (same module scope): a second
// `use std::sync::Mutex;` here would be a duplicate import (confirmed at Step 8).
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

pub trait PukaarCoreModule: Send + 'static {
    /// Uploads the files and queues `create_community`: `{"ok":true,"queued":id,"community":hex}` at once, or
    /// `error: …`. The community shows on the chain after a block (`chain_status`).
    fn community_create(&mut self, genesis_json: String) -> String;
    /// Signs a join request with both keys and sends it to the community: `{"ok":true,"queued":id,"community":hex}`.
    /// `my_identity.pending` is "requested" until an admin approves.
    fn community_join(&mut self, community_hex: String) -> String;
    /// Admin only. Hides the join request of this person and sends them a signed decline. It writes
    /// nothing to the chain and costs no fee. A new request from them shows again. `ok` or `error: …`.
    fn reject_join(&mut self, subject_hex: String) -> String;
    /// Cancels our join request (waiting, declined, or used by an earlier approval) and sends a new one
    /// with a fresh profile file: `{"ok":true,"queued":id}`. Refused for a member that has a role.
    fn join_again(&mut self) -> String;
    /// Drop this device's copy of the community (no event is published); the key stays, so
    /// rejoining is the same person. `ok` or `error: …`.
    fn leave_community(&mut self) -> String;
    /// Our identity (`Node::identity_json`), plus `account` (base58) and `initial_key` (hex), both also
    /// before any community, `pending`, `request_until`, `request_left` and `delivery`.
    fn my_identity(&mut self) -> String;
    /// A password-sealed backup of this identity: one `pukaar-id-1:…` line, or `error: …`.
    fn export_identity(&mut self, password: String) -> String;
    /// Restore a backup on a fresh device (no community yet): `ok` or `error: …`. Publishing is
    /// refused until our own history is back (`my_identity().syncing_own_history`).
    fn import_identity(&mut self, blob: String, password: String) -> String;
    /// Stop waiting for a restored identity's history (allowed 10 min after the restore).
    fn skip_history_sync(&mut self) -> String;
    /// Seals and uploads the profile and announces it to the community: members see it at once. The chain
    /// pointer follows at the next admin `send_batch`. `{"ok":true,"queued":id}`. `bio`, `experience` and
    /// `socials` are optional: a call with the name only keeps working, and clears all three. `socials` is
    /// JSON, at most 4 pairs: `[["github","github.com/asha"]]`. Labels: website, github, x, linkedin, telegram, working (currently working on), other.
    /// `private` is "1" to show other members the name and the role only (the app hides the rest), or empty.
    fn set_profile(
        &mut self,
        display_name: String,
        bio: Option<String>,
        experience: Option<String>,
        socials: Option<String>,
        private: Option<String>,
    ) -> String;
    /// Admin only. Signs the display name of a steward or an admin and queues the chain pointer at once
    /// (one fee, no batch). Readers accept a staff name only with the signature of an admin.
    /// `{"ok":true,"queued":id}`. A super admin names another admin, an admin names stewards and itself.
    fn set_staff_name(&mut self, subject_hex: String, name: String) -> String;
    /// Held until an admin calls `send_batch`. `name` is required for steward/admin and optional for
    /// residents. Only a super admin
    /// grants "admin" or changes an admin's role; nobody changes a super admin's.
    fn grant_role(&mut self, subject_hex: String, role: String, name: String) -> String;
    /// Admin only (the rules reject anyone else's); `reason` is required. Revoking an admin is
    /// a super admin's call; a super admin can't be revoked.
    fn revoke_role(&mut self, subject_hex: String, reason: String) -> String;
    /// Super admin only: a second super admin (a named member; at most two), made an admin too.
    fn add_super_admin(&mut self, subject_hex: String) -> String;
    /// Super admin only, on the other super admin, who stays an admin.
    fn remove_super_admin(&mut self, subject_hex: String) -> String;
    /// Super admin only: hand our place to `to_hex` (made an admin too); we stay an admin.
    fn transfer_super_admin(&mut self, to_hex: String) -> String;
    /// Super admin only, on an admin who isn't one: they keep admin powers until `deadline`
    /// (unix seconds, now or later), then become a steward (`outcome` "steward") or leave
    /// ("remove"). `reason` is required. Replaces their earlier notice.
    fn admin_notice(
        &mut self,
        subject_hex: String,
        outcome: String,
        deadline: i64,
        reason: String,
    ) -> String;
    /// Super admin only, before the notice is sealed.
    fn cancel_notice(&mut self, subject_hex: String) -> String;
    /// Super admin only: the notice ends now and is sealed at once.
    fn end_notice_now(&mut self, subject_hex: String) -> String;
    fn add_location(&mut self, code: String, label: String, group: String) -> String;
    /// Admin only. Never a delete: refused with `error: W-01 has 2 open issues` while any
    /// issue there is still open. Retired locations take no new reports. `reason` is required.
    fn retire_location(&mut self, code: String, reason: String) -> String;
    /// Admin only; makes a retired location reportable again. `reason` is required.
    fn restore_location(&mut self, code: String, reason: String) -> String;
    /// Admin only. New name and group; the code never changes. Both are required.
    fn edit_location(&mut self, code: String, label: String, group: String) -> String;
    /// Admin only, and only for a location no report ever named (`error: W-01 has had reports:
    /// retire it instead`). It stays pending removal for 30 days, then is hidden for good
    /// (the signed events stay). `reason` is required.
    fn remove_location(&mut self, code: String, reason: String) -> String;
    /// Admin only; brings back a location pending removal, within the 30 days. `reason` is required.
    fn undo_remove_location(&mut self, code: String, reason: String) -> String;
    /// `location` is a code from the places list of the community, or "other" with a `landmark` note.
    fn report(
        &mut self,
        category: String,
        location: String,
        landmark: String,
        text: String,
    ) -> String;
    /// action = acknowledge|update|claim_resolved|confirm|reopen|close_wontfix|mark_duplicate|comment
    fn act(
        &mut self,
        issue_hex: String,
        action: String,
        note: String,
        next_step: String,
        eta_h: i64,
    ) -> String;
    fn list_issues(&mut self) -> String;
    fn issue_timeline(&mut self, issue_hex: String) -> String;
    fn community_info(&mut self) -> String;
    /// The page of one member of this community, removed ones too: name, role, joining time (`granted_at_ms`), bio,
    /// experience, `socials` and the pointer state. It reads caches only. `error: …` for a key that is no member.
    fn member_profile(&mut self, key_hex: String) -> String;
    fn checkpoint_now(&mut self) -> String;
    /// Any active member. Queues one `anchor` write for the record as it is now: `{"ok":true,"queued":id}`. It costs
    /// about 523,304 lepta from the account of the member. It reads the chain first and refuses a record that is
    /// anchored already, because a failed call costs about 4 M lepta. The result shows in `community_info.last_anchor`.
    fn anchor_now(&mut self) -> String;
    fn record_anchor(&mut self, heads_json: String, lez_ref: String) -> String;
    /// The state of each queued chain write: `key` (the wallet key import), `writes` (id, kind, state,
    /// short tx hash, reason, items) and `waiting` (writes held for `send_batch`).
    fn chain_status(&mut self) -> String;
    /// Admin only: send the held approvals, role changes and revokes, and the profile refreshes of the
    /// members, in batches of 10. `{"ok":true,"queued":[ids]}`.
    fn send_batch(&mut self) -> String;
    /// The meetings of this member, with one invitee (1:1) or up to 8. Each row has `desc`, a `log` of who proposed, accepted, declined,
    /// cancelled or left and when, `organizer` and `invitees` (`with`, `name`, `you`, `state`: pending, accepted, declined or left)
    /// and `my_answer` (an invitee's own state, null for the organizer). `with` is the other person of a 1:1 meeting.
    /// A meeting is confirmed once every invitee answered and at least one accepted: `{"meetings":[…],"share":bool,"lead_min":n,"backup":{…}}`. Times are UTC ms.
    fn meet_list(&mut self) -> String;
    /// The free/busy view for a meeting with `other_hex`: our busy ranges, theirs when they share, and the
    /// next 7 days of slots of `len_min` minutes from `from_ms`: `{"shared","mine","theirs","slots"}`.
    fn meet_slots(&mut self, other_hex: String, from_ms: f64, len_min: f64) -> String;
    /// What a time runs into, in our calendar and in the summary of `other_hex`: `{"mine":[…],"theirs":[…]}`.
    fn meet_check(&mut self, other_hex: String, start_ms: f64, end_ms: f64) -> String;
    /// Saves a proposal and sends it, sealed, to `other_hex`, one key or up to 8 keys separated by commas, all members of the
    /// community: `{"ok":true,"id":hex}`. A clash does not stop it.
    /// `desc` is an optional plain-text description (up to 500 characters, no control characters), empty for none.
    fn meet_propose(
        &mut self,
        other_hex: String,
        start_ms: f64,
        end_ms: f64,
        desc: String,
    ) -> String;
    /// An invitee accepts a proposal that is not over; the organizer and the other invitees are told. `ok` or `error: …`.
    fn meet_accept(&mut self, id_hex: String) -> String;
    /// An invitee declines a proposal: the slot is free again. `ok` or `error: …`.
    fn meet_decline(&mut self, id_hex: String) -> String;
    /// The organizer cancels a meeting for everybody. An invitee who accepted leaves: only their part ends. `ok` or `error: …`.
    fn meet_cancel(&mut self, id_hex: String) -> String;
    /// Share the free/busy summary with the community (1) or with nobody (0), and the reminder lead time in minutes.
    fn meet_prefs(&mut self, share: i64, lead_min: f64) -> String;
    /// Encrypts the meeting history and uploads it to Storage in the background. `meet_list().backup` shows the result.
    fn meet_backup(&mut self) -> String;
    /// Reads the CID of your backup from the chain (a typed `cid` is used only when the chain has none), downloads it
    /// from Storage in the background and adds the meetings that are missing.
    fn meet_restore(&mut self, cid: String) -> String;
    /// Starts `chat_module` on the Delivery preset `logos.dev`, reads its installation address (a new one at each start)
    /// and announces it to the community, signed. Only an active member can. The core also does this by itself in the
    /// background. Safe to call again: `{"address", "delivery", "detail", "adopted", "preset", "note"}`, or `error: …`.
    /// `note` is set when chat, not Pukaar, created the shared Delivery node (its setup then differs from Pukaar's).
    fn chat_start(&mut self) -> String;
    /// The chat list of an active member: `{"threads":[{"key","name","preview","last_ms","queued","history_only",
    /// "has_address","unread"}],"unread":bool,"known":[keys whose chat address arrived],"chat":{"ok","status"|"error"},"problem"}`, newest first.
    /// One thread per person, old conversations and the new one together. A group of the community is a row too, with
    /// `"group":true`, `key` its conversation id, `name` its name, `members` (in the group) and `pending` (added, not in yet).
    /// It reads the chat module, so the screen polls it.
    fn chat_threads(&mut self) -> String;
    /// Marks a thread as read, up to its newest message: its `unread` flag and the total `unread` go out. `key_hex` is a
    /// member's key, or the `key` of a group row (its conversation id). The mark is kept in the community's chat file.
    /// `{"ok":true}`, or `error: …`.
    fn chat_mark_read(&mut self, key_hex: String) -> String;
    /// A thread, by the `key` of its row: `{"messages":[{"from_self","content","ts_ms","old","queued"}]}`, oldest first.
    /// `old` is a message of a conversation from before a restart (read only), `queued` a message that is not sent yet.
    /// In a group a message that came in also has `sender_key` (the member's key, or the chat address when no member
    /// announced it) and `sender_name` (null when the member has no name).
    fn chat_messages(&mut self, key_hex: String) -> String;
    /// Sends a message to an active member, or to a group (the `key` of its row). It is kept first and sent at once if
    /// their chat address is known (a group: once the members that were added have joined); if not (or if chat is down)
    /// it waits in a local queue and goes out by itself: `{"ok":true,"sent":bool,"why"}`. `error: …` for a message that
    /// is refused (empty, too long, not a member).
    fn chat_send(&mut self, key_hex: String, text: String) -> String;
    /// Makes a group with `name` and the active members in `members_hex` (keys, separated by commas). The group is in the
    /// chat list at once. A member whose chat address has not arrived is added when it does. `{"ok":true,"convo"}`, or
    /// `error: …`.
    fn chat_group_create(&mut self, name: String, members_hex: String) -> String;
    /// Adds active members (keys, separated by commas) to a group of the community; the ones in it already are skipped.
    /// `{"ok":true}`, or `error: …`.
    fn chat_group_add(&mut self, convo: String, members_hex: String) -> String;
    /// A group for its header: `{"ok":true,"name","history_only","members":[{"key","name","me","pending"}],"mover",
    /// "mover_name","mover_me","fallback","next"}`. A member that waits for their chat address, or for the group to commit
    /// the add, is `pending`. When a member restarted, the group moves to a new group by itself: `mover` is the member
    /// who does it (null when nothing is to do), `fallback` is true when they did not do it in time, and `next` is the new
    /// group once it exists.
    fn chat_group_info(&mut self, convo: String) -> String;
    /// Starts a group again by hand, the fallback when its mover did not act: a new group with the same name and the same
    /// active members, linked to the old one. A new group that exists already is given back, not made twice.
    /// `{"ok":true,"convo"}`, or `error: …`.
    fn chat_group_again(&mut self, convo: String) -> String;
    /// The projects of the members (ours first): `{"community","projects":[{id,name,tagline,description,repo,links,about,readme,
    /// image_url,image_cid,cover_custom,fetched_ms,fetch_error,author,author_name,account,own}],"mine","max","can_add","why","saving","error"}`.
    /// `image_url` is `covers/<cid>`, in the folder of the installed pukaar_ui where the page may load it, or null.
    fn showcase_list(&mut self) -> String;
    /// Adds a project (no `id`) or changes one of ours, then publishes the whole list: `{"ok":true,"queued":id}`.
    /// `project_json` is `{"id","name","tagline","description","repo":"github.com/owner/repo","links":[["live","https://…"]],
    /// "cover_path","github_cover"}`. `cover_path` (optional) is a local PNG, JPEG or WebP of at most 200 KiB that the core
    /// reads: it becomes the cover and GitHub's card never replaces it. `github_cover: true` goes back to the card.
    /// Link kinds: live, code, slides, paper, files. GitHub is asked for the description, the README and the card in the
    /// background; a failure is saved as `fetch_error`. At most 6 projects. Only an active member can.
    fn showcase_save(&mut self, project_json: String) -> String;
    /// Removes one of our projects and publishes the list (an empty one after the last): `{"ok":true,"queued":id}`.
    fn showcase_remove(&mut self, id: String) -> String;
    /// Asks GitHub again for one of our projects, at most once per 10 minutes: `{"ok":true,"queued":id}`.
    fn showcase_refresh(&mut self, id: String) -> String;
    /// Checks a cover file picked in the form, as `showcase_save` will, and copies it where the page can show it:
    /// `{"ok":true,"image_url":"covers/preview-…"}` (null on a host with no plugin folder), or `error: …` in words.
    fn showcase_cover(&mut self, path: String) -> String;
    fn on_context_ready(&mut self, _ctx: &RustModuleContext) {}
}

// The builder writes the scaffold here: install, RustModuleContext, modules(), emitters.
include!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/generated/provider_gen.rs"
));

/// A peer's `ChainPending` is shown this long.
const PEER_PENDING_FOR: Duration = Duration::from_secs(30 * 60);
const HEADS_EVERY: Duration = Duration::from_secs(60);
/// Our open meeting messages go out again this often (Delivery gives no acknowledgement).
const MEET_EVERY: Duration = Duration::from_secs(300);
/// A node asks its peers for the profile and showcase announces that it lacks when it comes online, then this often.
const ANNOUNCE_REQ_EVERY: Duration = Duration::from_secs(600);
const ANSWER_EVERY: Duration = Duration::from_secs(10);
/// Received events reach the disk at most this often (see `Shared::save_due`).
const SAVE_EVERY: Duration = Duration::from_secs(2);
/// Bound on each Delivery call. A healthy one answers in 10-50 ms, but the protocol default is
/// 20 s, which is ALSO the UI's whole budget for a call to us: this module runs one call at a
/// time, so while Delivery was unreachable every poll's flush() blocked 20 s and any call queued
/// behind it (an import, a report) timed out. Seen in Basecamp: "no listener at
/// local:logos_delivery_module_…" every 20 s, then `import_identity timed out after 20000ms`.
const DELIVERY_TIMEOUT: Duration = Duration::from_secs(5);
/// After a Delivery failure, flush() leaves Delivery alone this long, so a dead Delivery costs
/// one DELIVERY_TIMEOUT stall per window instead of one per call.
const RETRY_AFTER: Duration = Duration::from_secs(10);

/// Delivery bring-up, advanced one step per flush(). Not done in on_context_ready: the host
/// authorises our calls to delivery_module only after that returns, so a createNode/start made
/// there fails "unauthorized", the node never starts, and nothing ever crosses (seen headless).
/// Only moves forward, so a nodeStarted that lands mid-flush is never overwritten; the one way back
/// is to Down, when Delivery's host restarted without its node (see `advance`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
enum Link {
    #[default]
    Down,
    /// Node created and our two subscriptions live: never redone, so a failed start retries
    /// only start (redoing this step leaked a listener thread per 2 s poll).
    Listening,
    /// start() dispatched; nodeStarted moves it on.
    Starting,
    Started,
    /// Channel open on our community: the outbox goes out.
    Open,
}

struct Shared {
    dir: PathBuf,
    node: Option<Node>,
    /// Wire messages waiting to go out. Only drained inside module method calls,
    /// so Delivery is never called from our own threads. What Delivery couldn't take stays here.
    outbox: Vec<Vec<u8>>,
    last_heads: Option<Instant>,
    last_answer: Option<Instant>,
    link: Link,
    /// Last Delivery failure, shown as `"delivery": "error: …"` until a later step succeeds.
    link_error: Option<String>,
    /// Delivery took a message but then couldn't get it onto the network (channelMessageError),
    /// until one gets through (channelMessageSent). Our calls all succeed meanwhile, so without
    /// this the UI said "online" while nothing left the device (seen live: every send failed
    /// "The node does not have a usable RLN membership").
    send_error: Option<String>,
    /// Set by a failed step: no Delivery call before then (see RETRY_AFTER).
    retry_at: Option<Instant>,
    /// Events arrived (on_wire) since the last save.
    dirty: bool,
    last_save: Instant,
    /// The chain writes that we queue (persisted in `writes.json`). Lock order: SHARED, then the queue.
    queue: SharedQueue,
    /// `Wire::ChainPending` from peers: (transaction hash, kind, when). Shown, never trusted.
    peers: Vec<(Key, WriteKind, Instant)>,
    /// The meetings of the community of `node` (`Meetings::for_community` loads them).
    meets: Meetings,
    /// When we last repeated our open meeting messages.
    last_meet: Option<Instant>,
    /// When we last asked the peers for profile announces.
    last_announce_req: Option<Instant>,
    /// The chat addresses, the conversation links and the unsent messages of the community of `node` (`chat.rs`).
    chats: ChatBook,
}

impl Shared {
    /// Write the replica now. A failed write leaves `dirty` set, so a later poll retries it.
    fn persist(&mut self) {
        self.dirty = !self.node.as_ref().is_none_or(|n| save(n, &self.dir));
        self.last_save = Instant::now();
    }

    /// Save what on_wire marked dirty, at most every SAVE_EVERY (or `force`d, at unload).
    // ponytail: one whole-file rewrite per 2 s window instead of per received event, so a
    // crash loses at most ~2 s of RECEIVED events, which peers re-send (anti-entropy); our own
    // events are saved the moment they are signed (`write`). Append-only log if this ever matters.
    fn save_due(&mut self, force: bool) {
        if self.dirty && (force || self.last_save.elapsed() >= SAVE_EVERY) {
            self.persist();
        }
    }
}

static SHARED: Mutex<Option<Shared>> = Mutex::new(None);

fn now() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

/// The one LEZ account of the user: it pays the fee of every write, so the user funds it. A first transfer
/// must name it by its initial key (LEZ v0.4); later ones, and a bridge deposit, by the account (base58).
fn set_funding(v: &mut serde_json::Value, key: &SigningKey) {
    let secret = derive_lez_secret(&key.to_bytes());
    v["account"] = pukaar_logic::chain::b58(&lez_account_id(&secret)).into();
    v["initial_key"] = lez_initial_key_hex(&secret).into();
}

fn err(e: impl std::fmt::Display) -> String {
    format!("error: {e}")
}

fn now_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

/// The answer of a method that queued a write: it never waits for the chain.
fn queued_reply(ids: &[u64]) -> String {
    match ids {
        [id] => serde_json::json!({ "ok": true, "queued": id }),
        _ => serde_json::json!({ "ok": true, "queued": ids }),
    }
    .to_string()
}

/// The reply of a method that queued one entry, or its refusal.
fn id_reply(r: Result<u64, String>) -> String {
    r.map(|id| queued_reply(&[id])).unwrap_or_else(err)
}

/// A place edit of an admin.
fn place(req: Place) -> String {
    id_reply(queued(|node, q, _| ops::place_edit(node, q, req, now_ms())))
}

/// The notice methods are not part of this version (O7). The UI offers no notice, and the answer is plain.
fn later() -> String {
    err("Notices are not part of this version.")
}

const NO_COMMUNITY: &str = "no community yet: create or join one";

/// Save the replica; a failure is logged, never fatal (the events are still in memory).
/// Returns whether it reached the disk.
fn save(node: &Node, dir: &Path) -> bool {
    let r = persist::save(node, dir);
    if let Err(e) = &r {
        eprintln!("pukaar: save failed: {e}");
    }
    r.is_ok()
}

/// Delivery methods answer `{"success", "value", "error"}`, so a refusal ("context not
/// initialized") arrives as `Ok`: fold it into the error it is.
fn delivered(
    method: &str,
    r: Result<serde_json::Value, logos_rust_sdk::LogosError>,
) -> Result<(), String> {
    let v = r.map_err(|e| format!("{method}: {e}"))?;
    match v.get("success").unwrap_or(&v) {
        serde_json::Value::Bool(false) => Err(format!(
            "{method}: {}",
            v.get("error")
                .and_then(serde_json::Value::as_str)
                .unwrap_or("refused")
        )),
        _ => Ok(()),
    }
}

/// `delivered` for a step that is idempotent: Delivery is a shared, long-lived module, so another
/// module, an earlier load of ours, or a leave_community whose channelClose failed may already have done
/// it, and Delivery then refuses with "already initialized" / "already exists". The state we wanted
/// holds, so that refusal is success.
fn delivered_once(
    method: &str,
    r: Result<serde_json::Value, logos_rust_sdk::LogosError>,
) -> Result<(), String> {
    delivered(method, r).or_else(|e| e.contains("already ").then_some(()).ok_or(e))
}

/// Record the outcome of a bring-up step. An error keeps the link where it is, so the first flush
/// after RETRY_AFTER retries that step, unless Delivery lost its node: its host restarted, and
/// only a new createNode, start and channelCreate bring it back (before, every later send was
/// refused "Context not initialized" and nothing went out until Basecamp restarted).
fn advance(r: Result<Link, String>) {
    if let Some(sh) = SHARED.lock().unwrap().as_mut() {
        match r {
            Ok(l) => {
                sh.link = sh.link.max(l);
                sh.link_error = None;
                sh.retry_at = None;
            }
            Err(e) => {
                if lost_node(&e) {
                    sh.link = Link::Down;
                }
                sh.link_error = Some(e);
                sh.retry_at = Some(Instant::now() + RETRY_AFTER);
            }
        }
    }
}

fn delivery_status() -> String {
    match SHARED.lock().unwrap().as_ref() {
        None => "module not ready".into(),
        Some(Shared {
            link_error: Some(e),
            ..
        })
        | Some(Shared {
            send_error: Some(e),
            ..
        }) => err(e),
        Some(sh) => format!("{:?}", sh.link),
    }
}

/// Run `handle` on every `decode`d event from `sub`, on a thread of its own.
fn listen<T: 'static>(
    sub: Result<logos_rust_sdk::EventSubscription, logos_rust_sdk::LogosError>,
    decode: fn(&logos_rust_sdk::EventData) -> Option<T>,
    handle: fn(T),
) -> Result<(), String> {
    let sub = sub.map_err(|e| format!("subscribe: {e}"))?;
    std::thread::spawn(move || sub.filter_map(|ev| decode(&ev)).for_each(handle));
    Ok(())
}

/// Set once our event listeners exist: the SDK re-arms them when Delivery's host restarts, so a
/// bring-up after that only redoes createNode (a second set would handle every message twice).
static LISTENING: AtomicBool = AtomicBool::new(false);

/// Note a channel send's final outcome (see `Shared::send_error`).
fn sent(error: Option<String>) {
    if let Some(sh) = SHARED.lock().unwrap().as_mut() {
        sh.send_error = error.map(|e| format!("messages aren't reaching the network ({e})"));
    }
}

/// createNode (another module may own it), then subscribe.
// ponytail: if a later subscribe fails after an earlier one worked, the retry adds one duplicate
// listener (harmless: advance, on_wire and sent are idempotent); split the step if that matters.
fn create_and_listen() -> Result<(), String> {
    use delivery_module::DeliveryModuleClient as D;
    // PUKAAR_DELIVERY_CFG overrides the network (LAN entry-node, L2).
    let cfg = std::env::var("PUKAAR_DELIVERY_CFG").unwrap_or_else(|_| DELIVERY_CFG.to_string());
    delivered_once(
        "createNode",
        modules()
            .delivery_module
            .create_node_with_timeout(&cfg, DELIVERY_TIMEOUT),
    )?;
    if LISTENING.load(Ordering::Relaxed) {
        return Ok(());
    }
    listen(
        modules().delivery_module.on_node_started(),
        D::decode_node_started,
        |ev| {
            // A failed start (e.g. the node was already running) still lets us try the channel
            // (after RETRY_AFTER).
            advance(Ok(Link::Started));
            if !ev.success {
                advance(Err(format!("nodeStarted: {}", ev.message)));
            }
        },
    )?;
    listen(
        modules().delivery_module.on_channel_message_received(),
        D::decode_channel_message_received,
        |m| on_wire(&m.channel_id, &m.payload),
    )?;
    listen(
        modules().delivery_module.on_channel_message_error(),
        D::decode_channel_message_error,
        |m| sent(Some(m.error)),
    )?;
    listen(
        modules().delivery_module.on_channel_message_sent(),
        D::decode_channel_message_sent,
        |_| sent(None),
    )?;
    LISTENING.store(true, Ordering::Relaxed);
    Ok(())
}

fn open_channel(community_hex: &str, me_hex: &str) -> Result<(), String> {
    let topic = format!("/pukaar/2/community-{community_hex}/proto");
    // An existing channel (our earlier load, or a failed channelClose) already carries our community.
    delivered_once(
        "channelCreate",
        modules().delivery_module.channel_create_with_timeout(
            community_hex,
            &topic,
            me_hex,
            DELIVERY_TIMEOUT,
        ),
    )
}

/// Back the roles of `node` with chain reads. The reads run on a thread (see `chain_tick`) through a `Gate`:
/// without a usable program id (not deployed yet, or a bad `PUKAAR_PROGRAM_ID`) the chain is attached with the
/// zero id, and the gate refuses every call with the reason, which then shows as `community_info.chain.error`.
fn wire_chain(node: &mut Node, dir: &Path) {
    let program = program_id().unwrap_or([0; 32]);
    let me = lez_account_id(&derive_lez_secret(&node.key.to_bytes()));
    let chain = Chain::shared(program, node.store.community, me);
    chain.lock().unwrap().persist_in(dir); // the accounts that earlier runs read, a removed member too
    node.attach_chain(chain);
    let fetched = Fetched::shared();
    fetched
        .lock()
        .unwrap()
        .persist_in(dir, &node.store.community); // the announces that no admin batch sent yet
    node.attach_fetched(fetched);
}

/// The Storage client of this module, made on the first sync. Its temp files and its data live in
/// `dir`, the module data dir of this profile.
static STORE: OnceLock<storage::LogosStore> = OnceLock::new();

fn store(dir: PathBuf) -> &'static storage::LogosStore {
    STORE.get_or_init(|| storage::LogosStore::new(dir))
}

/// The wallet of this module: the LEZ wallet crate, with the key in memory only.
static WRITER: OnceLock<wallet::WalletWriter<HttpRpc>> = OnceLock::new();

/// Start a chain read and a Storage fetch when one is due (at most one per 10 s). It never runs
/// inside the call that the UI waits on: the thread fills the caches and the calls read the cached
/// copies. Storage can take a minute on a cold start, which only delays the names and the settings.
fn chain_tick() {
    let parts = {
        let g = SHARED.lock().unwrap();
        let sh = g.as_ref();
        let node = sh.and_then(|sh| sh.node.as_ref());
        node.and_then(|n| {
            Some((
                n.chain.clone()?,
                n.fetched.clone()?,
                n.key.clone(),
                sh?.dir.clone(),
            ))
        })
    };
    let Some((chain, fetched, key, dir)) = parts else {
        return;
    };
    if !chain.lock().unwrap().start() {
        return;
    }
    std::thread::spawn(move || {
        sync_once(&Gate::from_env(), store(dir), &chain, &fetched, &key);
        // Storage failed for some file: ask the peers for it over Delivery (the outbox goes out in `flush`).
        let asks = std::mem::take(&mut fetched.lock().unwrap().out);
        if let Some(sh) = SHARED.lock().unwrap().as_mut() {
            sh.outbox.extend(asks.iter().map(Wire::encode));
        }
    });
}

/// Run one step of the write queue when one is due (one start per 5 s, one entry per step). Like
/// `chain_tick`, it runs on a thread: a send, a poll and an upload can take seconds and a module
/// call never waits for them. Nothing is signed or sent unless an entry was queued by a method that
/// the user called.
fn write_tick() {
    let parts = {
        let g = SHARED.lock().unwrap();
        let sh = g.as_ref();
        let node = sh.and_then(|sh| sh.node.as_ref());
        node.and_then(|n| {
            Some((
                n.chain.clone()?,
                n.fetched.clone()?,
                n.key.clone(),
                sh?.dir.clone(),
                sh?.queue.clone(),
            ))
        })
    };
    let Some((chain, fetched, key, dir, queue)) = parts else {
        return;
    };
    // No usable program id: the gate refuses every call of the queue with the reason, so each write shows it.
    let program = program_id().unwrap_or([0; 32]);
    {
        let mut q = queue.lock().unwrap();
        if !q.wants_tick() || !q.start() {
            return;
        }
    }
    std::thread::spawn(move || {
        let broadcast = |m: Wire| {
            if let Some(sh) = SHARED.lock().unwrap().as_mut() {
                sh.outbox.push(m.encode());
            }
        };
        let rpc = Gate::from_env();
        let env = queue::Env {
            writer: WRITER.get_or_init(|| {
                wallet::WalletWriter::new(
                    dir.join("wallet"),
                    rpc_url(),
                    HttpRpc::new(&rpc_url()),
                    pinned(),
                )
            }),
            rpc: &rpc,
            store: store(dir.clone()),
            chain: &chain,
            fetched: &fetched,
            key: &key,
            program,
            now_ms: now_ms(),
            broadcast: &broadcast,
            http: &pukaar_logic::github::get,
        };
        // A panic must not freeze the queue for good.
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| queue::tick(&queue, &env)))
            .is_err()
        {
            queue.lock().map(|mut q| q.unbusy()).ok();
        }
    });
}

/// Called from the Delivery event thread for every channel message; only our community's count
/// (a channel left behind by leave_community must not feed the new community, e.g. a restore's Heads).
fn on_wire(channel: &str, bytes: &[u8]) {
    let mut g = SHARED.lock().unwrap();
    let Some(Shared {
        node: Some(node),
        outbox,
        last_answer,
        dirty,
        queue,
        peers,
        meets,
        chats,
        dir,
        ..
    }) = g.as_mut()
    else {
        return;
    };
    if channel != hex::encode(node.store.community) {
        return;
    }
    match Wire::decode(bytes) {
        Some(Wire::Event(b)) => {
            // fork evidence is held and saved too, and a winning twin changes the board
            *dirty |= matches!(
                node.receive(&b),
                Ok(Accept::New | Accept::Fork | Accept::Rejected(_))
            );
        }
        Some(Wire::Heads(theirs)) => {
            *dirty |= node.observe_heads(&theirs); // true: a restore's wait just ended
            if last_answer.is_some_and(|t| t.elapsed() < ANSWER_EVERY) {
                return; // answered one recently
            }
            // Everyone re-sends their OWN missing events; only the kiosk (admin) and 3 elected
            // peers re-send everyone's, so a newcomer gets 3-4 copies instead of 30.
            *last_answer = Some(Instant::now());
            let members = node.approved_keys();
            let me = node.me();
            let kiosk = node.role_now(&me).is_some_and(|r| r >= Rank::Admin);
            let batch = if kiosk || should_answer(&me, &members, bytes, now() / 60) {
                to_resend(&node.store, &theirs)
            } else {
                to_resend_own(&node.store, &theirs, &me)
            };
            outbox.extend(batch.into_iter().map(|b| Wire::Event(b).encode()));
        }
        // The account of a join request is read from the chain, and the request is kept: the admin sees
        // it in `community_info.pending` and approves it with `grant_role`.
        Some(Wire::JoinReq(req)) => {
            node.on_join_req(&req);
            queue
                .lock()
                .unwrap()
                .keep_request(&node.store.community, &req, now_ms());
        }
        // An admin turned our request down. Only a request that we sent, from an admin, counts.
        Some(Wire::JoinDecline {
            community,
            request_id,
            admin,
            sig,
        }) => {
            ops::on_decline(
                node,
                &mut queue.lock().unwrap(),
                &community,
                &request_id,
                &admin,
                &sig,
            );
        }
        // The fetchers read the file of an announce and show the newer name.
        Some(Wire::ProfileAnnounce(a)) => {
            node.on_announce(a);
        }
        // The same with the file inside: an admin can approve without a download from the author.
        Some(Wire::ProfileBlob { announce, file }) => {
            node.on_profile_blob(announce, file);
        }
        // A peer asks for the announces that it lacks: the answer is one `ProfileAnnounce` each.
        Some(w @ Wire::AnnounceReq(_)) => {
            outbox.extend(
                node.on_announce_req(&w, now() / 60)
                    .iter()
                    .map(Wire::encode),
            );
        }
        // A member's new showcase file, and a peer that asks for the showcase announces that it lacks.
        Some(Wire::ShowcaseAnnounce(a)) => {
            node.on_showcase_announce(a);
        }
        Some(w @ Wire::ShowcaseReq(_)) => {
            outbox.extend(
                node.on_showcase_req(&w, now() / 60)
                    .iter()
                    .map(Wire::encode),
            );
        }
        // A community file over Delivery, for a node whose Storage cannot reach the one that holds it.
        Some(w @ (Wire::BlobReq { .. } | Wire::BlobChunk { .. })) => {
            outbox.extend(node.on_blob(&w, now() / 60).iter().map(Wire::encode));
        }
        // A meeting message for us, or a free/busy summary. A change of our busy ranges gives a new summary.
        Some(Wire::Meet(sealed)) => {
            let (community, members) = (node.store.community, node.approved_keys());
            outbox.extend(meets.for_community(dir, &community).on_meet(
                &node.key,
                &community,
                &sealed,
                &members,
                now_ms(),
            ));
        }
        Some(Wire::Busy(b)) => {
            let (community, members) = (node.store.community, node.approved_keys());
            meets
                .for_community(dir, &community)
                .on_busy(&community, &b, &members);
        }
        // A member's chat address. The core sends what waits for them at its next background step.
        Some(Wire::ChatAddr(m)) => {
            let (community, members) = (node.store.community, node.approved_keys());
            chats
                .for_community(dir, &community)
                .on_addr(&community, &m, &members);
        }
        // A member came online and asks for the addresses: ours goes out again.
        Some(Wire::ChatAsk(m)) => {
            let (community, members) = (node.store.community, node.approved_keys());
            outbox.extend(chats.for_community(dir, &community).on_ask(
                &node.key,
                &community,
                &m,
                &members,
                now_ms(),
            ));
        }
        // Only recorded: `community_info.chain.pending_peers` shows it for a while.
        Some(Wire::ChainPending { tx, kind }) => {
            peers.retain(|(t, _, at)| *t != tx && at.elapsed() < PEER_PENDING_FOR);
            peers.push((tx, kind, Instant::now()));
            if peers.len() > 32 {
                peers.remove(0);
            }
        }
        None => {} // junk on the topic
    }
}

/// Send what's queued, plus our heads once a minute. The outbox waits until the channel is open.
fn send_queued(community: &str) -> Result<(), String> {
    let out = {
        let mut g = SHARED.lock().unwrap();
        let Some(Shared {
            node: Some(node),
            outbox,
            last_heads,
            meets,
            chats,
            last_meet,
            last_announce_req,
            dir,
            ..
        }) = g.as_mut()
        else {
            return Ok(());
        };
        if last_heads.is_none_or(|t| t.elapsed() >= HEADS_EVERY) {
            *last_heads = Some(Instant::now());
            outbox.push(heads_msg(&node.store).encode());
        }
        if last_announce_req.is_none_or(|t| t.elapsed() >= ANNOUNCE_REQ_EVERY) {
            *last_announce_req = Some(Instant::now());
            outbox.extend(node.announce_req().map(|w| w.encode()));
            outbox.extend(node.showcase_req().map(|w| w.encode()));
        }
        if last_meet.is_none_or(|t| t.elapsed() >= MEET_EVERY) {
            *last_meet = Some(Instant::now());
            outbox.extend(meets.for_community(dir, &node.store.community).resend(
                &node.key,
                &node.store.community,
                now_ms(),
            ));
            outbox.extend(
                chats
                    .for_community(dir, &node.store.community)
                    .resend(&node.key, &node.store.community),
            );
        }
        std::mem::take(outbox)
    };
    // Before, a send batch was dropped whole when Delivery didn't answer, so a join made while
    // Delivery was down waited for a peer's Heads to come back. Now it goes out on reconnect.
    // ponytail: while Delivery stays down one stale Heads per minute piles up here (tens of bytes
    // each, harmless when sent); drop queued Heads before adding a new one if outages run to days.
    let (unsent, err) = send_queue(out, |msg| {
        let r =
            modules()
                .delivery_module
                .channel_send_with_timeout(community, msg, DELIVERY_TIMEOUT);
        let answered = r.is_ok();
        delivered("channelSend", r).map_err(|e| SendError::new(answered, e))
    });
    if !unsent.is_empty() {
        // in front of anything on_wire queued meanwhile, in order
        if let Some(sh) = SHARED.lock().unwrap().as_mut() {
            sh.outbox.splice(..0, unsent);
        }
    }
    err.map_or(Ok(()), Err)
}

/// One Delivery step: bring the node up, open our community's channel, then send. The UI polls
/// my_identity every 2 s, so this runs often.
fn flush() {
    chain_tick();
    write_tick();
    chat::tick();
    let (link, ids) = {
        let mut g = SHARED.lock().unwrap();
        let Some(sh) = g.as_mut() else {
            return;
        };
        sh.save_due(false); // the poll is the clock for debounced saves
        if sh.retry_at.is_some_and(|t| Instant::now() < t) {
            return; // Delivery just failed: don't stall this call on it again (the outbox waits)
        }
        let ids = sh
            .node
            .as_ref()
            .map(|n| (hex::encode(n.store.community), hex::encode(n.me())));
        (sh.link, ids)
    };
    advance(match (link, ids) {
        (Link::Down, _) => create_and_listen().map(|()| Link::Listening),
        (Link::Listening, _) => delivered(
            "start",
            modules()
                .delivery_module
                .start_with_timeout(DELIVERY_TIMEOUT),
        )
        .map(|()| Link::Starting),
        (Link::Started, Some((community, me))) => {
            open_channel(&community, &me).map(|()| Link::Open)
        }
        (Link::Open, Some((community, _))) => send_queued(&community).map(|()| Link::Open),
        _ => return, // waiting for nodeStarted, or no community yet
    });
}

fn read<T>(f: impl FnOnce(&Node) -> T) -> Result<T, String> {
    let mut g = SHARED.lock().unwrap();
    let sh = g.as_mut().ok_or("module not ready")?;
    let node = sh.node.as_mut().ok_or(NO_COMMUNITY)?;
    node.apply_fetched(); // what Storage delivered since the last read
    Ok(f(node))
}

fn read_with_queue<T>(f: impl FnOnce(&Node, &Queue) -> T) -> Result<T, String> {
    let mut g = SHARED.lock().unwrap();
    let sh = g.as_mut().ok_or("module not ready")?;
    let node = sh.node.as_mut().ok_or(NO_COMMUNITY)?;
    node.apply_fetched();
    let q = sh.queue.lock().unwrap();
    Ok(f(node, &q))
}

/// Change our node, then save it. `f` may queue wire messages on the outbox.
fn write<T>(
    f: impl FnOnce(&mut Node, &mut Vec<Vec<u8>>) -> Result<T, String>,
) -> Result<T, String> {
    let mut g = SHARED.lock().unwrap();
    let sh = g.as_mut().ok_or("module not ready")?;
    let node = sh.node.as_mut().ok_or(NO_COMMUNITY)?;
    node.apply_fetched();
    let r = f(node, &mut sh.outbox)?;
    sh.persist(); // our own events are never debounced
    Ok(r)
}

/// Sign an event, save, queue it for sending. Rule violations are still published
/// (inert and visible, by design); the caller gets `rejected: <why>`.
fn publish_with(f: impl FnOnce(&mut Node) -> Result<Event, String>) -> String {
    let r = write(|node, outbox| {
        let e = f(node)?;
        outbox.push(Wire::Event(e.bytes.clone()).encode());
        Ok(match node.state().rejected.get(&e.id) {
            Some(why) => format!("rejected: {why}"),
            None => hex::encode(e.id),
        })
    });
    flush();
    r.unwrap_or_else(err)
}

fn publish(body: Body) -> String {
    publish_with(|n| n.publish(body, now()))
}

/// Create or join: install a fresh Node for this instance.
fn start_community(make: impl FnOnce(SigningKey, &Path) -> Result<Node, String>) -> String {
    let community = {
        let mut g = SHARED.lock().unwrap();
        let Some(sh) = g.as_mut() else {
            return err("module not ready");
        };
        if let Some(n) = &sh.node {
            return err(format!(
                "already in community {}",
                hex::encode(n.store.community)
            ));
        }
        let key = match persist::load_or_create_key(&sh.dir) {
            Ok(k) => k,
            Err(e) => return err(e),
        };
        let mut node = match make(key, &sh.dir) {
            Ok(n) => n,
            Err(e) => return err(e),
        };
        wire_chain(&mut node, &sh.dir);
        if let Err(e) = persist::save(&node, &sh.dir) {
            return err(e);
        }
        let community = hex::encode(node.store.community);
        // send what we just signed straight away
        sh.outbox.extend(
            node.store
                .events
                .values()
                .map(|e| Wire::Event(e.bytes.clone()).encode()),
        );
        sh.node = Some(node);
        community
    };
    flush();
    community
}

/// Run `f` on the node and the write queue. A method that queues a write goes through here: it adds
/// an entry and returns, it never waits for the chain, Storage or the wallet.
fn queued<T>(
    f: impl FnOnce(&Node, &mut Queue, &mut Vec<Vec<u8>>) -> Result<T, String>,
) -> Result<T, String> {
    let mut g = SHARED.lock().unwrap();
    let sh = g.as_mut().ok_or("module not ready")?;
    let node = sh.node.as_mut().ok_or(NO_COMMUNITY)?;
    node.apply_fetched();
    let mut q = sh.queue.lock().unwrap();
    f(node, &mut q, &mut sh.outbox)
}

/// Run `f` on the node and the meetings of its community. A method that sends puts the wire messages on the
/// outbox. It never waits for Delivery or Storage.
fn meet<T>(
    f: impl FnOnce(&Node, &mut Meetings, &mut Vec<Vec<u8>>) -> Result<T, String>,
) -> Result<T, String> {
    meet_q(|node, m, _, outbox| f(node, m, outbox))
}

/// `meet` with the write queue too, for the backup that ends in a chain write.
fn meet_q<T>(
    f: impl FnOnce(&Node, &mut Meetings, &mut Queue, &mut Vec<Vec<u8>>) -> Result<T, String>,
) -> Result<T, String> {
    let mut g = SHARED.lock().unwrap();
    let sh = g.as_mut().ok_or("module not ready")?;
    let node = sh.node.as_mut().ok_or(NO_COMMUNITY)?;
    node.apply_fetched();
    let mut q = sh.queue.lock().unwrap();
    f(
        node,
        sh.meets.for_community(&sh.dir, &node.store.community),
        &mut q,
        &mut sh.outbox,
    )
}

/// Run `f` on the node and the chat book of its community. `chat.rs` calls the chat module between two of these, never inside one.
fn chats<T>(
    f: impl FnOnce(&Node, &mut ChatBook, &mut Vec<Vec<u8>>) -> Result<T, String>,
) -> Result<T, String> {
    let mut g = SHARED.lock().unwrap();
    let sh = g.as_mut().ok_or("module not ready")?;
    let node = sh.node.as_mut().ok_or(NO_COMMUNITY)?;
    node.apply_fetched();
    f(
        node,
        sh.chats.for_community(&sh.dir, &node.store.community),
        &mut sh.outbox,
    )
}

/// `meet` for a method that sends: the reply is `ok`, or what `reply` makes of the result.
fn meet_send<T>(
    f: impl FnOnce(&Node, &mut Meetings) -> Result<(T, Vec<Vec<u8>>), String>,
    reply: impl FnOnce(T) -> String,
) -> String {
    let r = meet(|node, m, outbox| {
        let (t, out) = f(node, m)?;
        outbox.extend(out);
        Ok(t)
    });
    flush();
    r.map(reply).unwrap_or_else(err)
}

/// A Storage job of the meetings on a thread of its own (the UI gives a call 20 s). `finish` runs on the
/// result and keeps it in the meetings. Only one job runs at a time.
fn meet_job<R: Send + 'static, W: FnOnce(&'static storage::LogosStore) -> R + Send + 'static>(
    label: &'static str,
    start: impl FnOnce(&Node, &Meetings) -> Result<W, String>,
    finish: impl FnOnce(&Node, &mut Meetings, &mut Queue, R) + Send + 'static,
) -> String {
    let r = meet(|node, m, _| {
        if m.job.is_some() {
            return Err("A backup or a restore is running.".to_string());
        }
        let work = start(node, m)?;
        (m.job, m.job_error) = (Some(label), None);
        Ok((m.dir().to_path_buf(), work))
    });
    r.map(|(dir, work)| {
        std::thread::spawn(move || {
            let result = work(store(dir));
            let _ = meet_q(|node, m, q, _| {
                finish(node, m, q, result);
                Ok(())
            });
        });
        "ok".to_string()
    })
    .unwrap_or_else(err)
}

fn key_arg(hex: &str) -> Result<Key, String> {
    parse_id(hex).ok_or_else(|| "That is not a 64-character hex key.".to_string())
}

/// Keys in hex, separated by commas.
fn keys_arg(csv: &str) -> Result<Vec<Key>, String> {
    csv.split(',')
        .map(str::trim)
        .filter(|k| !k.is_empty())
        .map(key_arg)
        .collect()
}

/// A time in UTC milliseconds. The UI sends it as a JS number: a value past 32 bits reaches the core as
/// a float (`1781234567890.0`), which an `i64` parameter refuses, so the methods take `f64`.
fn ms_arg(v: f64) -> Result<u64, String> {
    if v.is_finite() && v >= 0.0 {
        Ok(v as u64)
    } else {
        Err("That time is not valid.".to_string())
    }
}

/// A whole number of minutes. Like the times, a number from the page can arrive as a float.
fn mins_arg(v: f64) -> Result<u64, String> {
    if v.is_finite() && v >= 0.0 && v.fract() == 0.0 {
        Ok(v as u64)
    } else {
        Err("Minutes must be a whole number.".to_string())
    }
}

/// The id of a meeting, or one of its answers: accept, decline or cancel.
fn meet_answer(id_hex: &str, act: Act) -> String {
    meet_send(
        |node, m| {
            Ok((
                (),
                m.answer(
                    &node.key,
                    &node.store.community,
                    &key_arg(id_hex)?,
                    act,
                    now_ms(),
                )?,
            ))
        },
        |()| "ok".into(),
    )
}

#[derive(Default)]
struct Pukaar;

/// Unload: flush what the debounce is still holding.
impl logos_rust_sdk::AboutToUnload for Pukaar {
    fn about_to_unload(&self) -> logos_rust_sdk::Shutdown {
        if let Some(sh) = SHARED.lock().unwrap().as_mut() {
            sh.save_due(true);
        }
        logos_rust_sdk::Shutdown::Synchronous
    }
}

impl PukaarCoreModule for Pukaar {
    fn community_create(&mut self, genesis_json: String) -> String {
        let g = match writes::genesis(&genesis_json) {
            Ok(g) => g,
            Err(e) => return err(e),
        };
        let dir = match SHARED.lock().unwrap().as_ref() {
            Some(sh) => sh.dir.clone(),
            None => return err("module not ready"),
        };
        let made = persist::load_or_create_key(&dir)
            .map_err(|e| e.to_string())
            .and_then(|key| ops::new_community(&key, &g));
        let ns = match made {
            Ok(ns) => ns,
            Err(e) => return err(e),
        };
        let community_id = ns.community_id;
        let started = start_community(|key, _| Ok(Node::join(key, community_id)));
        if started.starts_with("error:") {
            return started;
        }
        // The files go to Storage and the community to the chain in the background (the worker), then the
        // first profile of the admin.
        let r =
            queued(|node, q, _| Ok(ops::create_community(node, q, ns, &g.admin_name, now_ms())));
        flush();
        r.map(|id| {
            serde_json::json!({ "ok": true, "queued": id, "community": hex::encode(community_id) })
                .to_string()
        })
        .unwrap_or_else(err)
    }

    fn community_join(&mut self, community_hex: String) -> String {
        let Some(community) = parse_id(community_hex.trim()) else {
            return err("bad community id");
        };
        let started =
            start_community(|key, dir| Ok(persist::join_community(dir, key, community, now())));
        if started.starts_with("error:") {
            return started;
        }
        // Signed with both keys, sent, and kept: `my_identity.pending` is "requested".
        let r = queued(|node, q, outbox| {
            let (req, id) = ops::join(node, q, now_ms());
            outbox.push(Wire::JoinReq(req).encode());
            Ok(id)
        });
        flush();
        r.map(|id| {
            serde_json::json!({ "ok": true, "queued": id, "community": hex::encode(community) })
                .to_string()
        })
        .unwrap_or_else(err)
    }

    fn reject_join(&mut self, subject_hex: String) -> String {
        let r = queued(|node, q, outbox| {
            outbox.push(ops::reject(node, q, &subject_hex, now_ms())?);
            Ok(())
        });
        flush();
        r.map(|()| "ok".to_string()).unwrap_or_else(err)
    }

    fn join_again(&mut self) -> String {
        let r = queued(|node, q, outbox| {
            let (req, id) = ops::join_again(node, q, now_ms())?;
            outbox.push(Wire::JoinReq(req).encode());
            Ok(id)
        });
        flush();
        id_reply(r)
    }

    fn leave_community(&mut self) -> String {
        let r = (|| {
            let mut g = SHARED.lock().unwrap();
            let sh = g.as_mut().ok_or("module not ready")?;
            let community = sh.node.as_ref().ok_or(NO_COMMUNITY)?.store.community;
            persist::leave(&sh.dir, &community).map_err(|e| e.to_string())?;
            {
                // Writes of this community cannot run without its node: drop them, and the requests.
                let mut q = sh.queue.lock().unwrap();
                q.drop_community(&community);
                q.save();
            }
            sh.node = None;
            sh.outbox.clear();
            sh.last_heads = None;
            let was_open = sh.link == Link::Open;
            sh.link = sh.link.min(Link::Started); // the next community opens its own channel
            Ok::<_, String>(was_open.then(|| hex::encode(community)))
        })();
        match r {
            Ok(open) => {
                // best effort: on_wire ignores other channels anyway
                if let Some(community) = open {
                    let _ = modules()
                        .delivery_module
                        .channel_close_with_timeout(&community, DELIVERY_TIMEOUT);
                }
                "ok".into()
            }
            Err(e) => err(e),
        }
    }

    fn my_identity(&mut self) -> String {
        flush();
        let mut v = read_with_queue(|n, q| {
            let mut v: serde_json::Value = serde_json::from_str(&n.identity_json()).ok()?;
            v["name"] = ops::my_name(n, q).into();
            // A join request of ours is out ("requested", or "expired" after its day), or an admin turned it
            // down ("declined"). The user can send it again in the last two cases.
            if v["role"].is_null() {
                if let Some((pending, until)) = ops::my_pending(n, q, now_ms()) {
                    v["pending"] = pending.into();
                    if let Some(u) = until {
                        v["request_until"] = (u / 1000).into();
                        v["request_left"] = ops::left_text(u, now_ms()).into();
                    }
                }
            }
            set_funding(&mut v, &n.key);
            Some(v)
        })
        .ok()
        .flatten()
        .unwrap_or_else(|| serde_json::json!({ "community": null }));
        // No community yet: the account still shows, so the user can fund it before the first write.
        if v["account"].is_null() {
            let key = SHARED
                .lock()
                .unwrap()
                .as_ref()
                .and_then(|sh| persist::load_or_create_key(&sh.dir).ok());
            if let Some(key) = key {
                set_funding(&mut v, &key);
            }
        }
        v["delivery"] = delivery_status().into();
        v.to_string()
    }

    fn export_identity(&mut self, password: String) -> String {
        read(|n| identity::export_identity(&n.key, &n.store.community, &password))
            .and_then(|r| r)
            .unwrap_or_else(err)
    }

    fn import_identity(&mut self, blob: String, password: String) -> String {
        let r = (|| {
            let mut g = SHARED.lock().unwrap();
            let sh = g.as_mut().ok_or("module not ready")?;
            let mut node = identity::import_into(&sh.dir, &blob, &password, now())?;
            wire_chain(&mut node, &sh.dir);
            sh.node = Some(node);
            Ok::<_, String>("ok".to_string())
        })();
        flush(); // opens the channel; our heads go out and peers re-send our history
        r.unwrap_or_else(err)
    }

    fn skip_history_sync(&mut self) -> String {
        write(|n, _| n.skip_history_sync(now()))
            .map(|()| "ok".to_string())
            .unwrap_or_else(err)
    }

    fn set_profile(
        &mut self,
        display_name: String,
        bio: Option<String>,
        experience: Option<String>,
        socials: Option<String>,
        private: Option<String>,
    ) -> String {
        // Members read the new profile as soon as it is in Storage and announced. The chain pointer
        // follows at the next admin batch.
        let r = queued(|node, q, _| {
            let socials = profile::socials_from_json(socials.as_deref().unwrap_or(""))?;
            let about = profile::About {
                bio: bio.unwrap_or_default(),
                experience: experience.unwrap_or_default(),
                socials,
                private: private.as_deref() == Some("1"),
            };
            ops::set_profile(node, q, &display_name, &about, now_ms())
        });
        flush();
        id_reply(r)
    }

    fn set_staff_name(&mut self, subject_hex: String, name: String) -> String {
        let r = queued(|node, q, _| ops::set_staff_name(node, q, &subject_hex, &name, now_ms()));
        flush();
        id_reply(r)
    }

    fn grant_role(&mut self, subject_hex: String, role: String, name: String) -> String {
        id_reply(queued(|node, q, _| {
            ops::grant(node, q, &subject_hex, &role, &name, now_ms())
        }))
    }

    fn revoke_role(&mut self, subject_hex: String, reason: String) -> String {
        id_reply(queued(|node, q, _| {
            ops::revoke(node, q, &subject_hex, &reason, now_ms())
        }))
    }

    fn add_super_admin(&mut self, subject_hex: String) -> String {
        id_reply(queued(|node, q, _| {
            ops::super_admin(node, q, &subject_hex, SuperKind::Add, now_ms())
        }))
    }

    fn remove_super_admin(&mut self, subject_hex: String) -> String {
        id_reply(queued(|node, q, _| {
            ops::super_admin(node, q, &subject_hex, SuperKind::Remove, now_ms())
        }))
    }

    fn transfer_super_admin(&mut self, to_hex: String) -> String {
        id_reply(queued(|node, q, _| {
            ops::super_admin(node, q, &to_hex, SuperKind::Transfer, now_ms())
        }))
    }

    fn admin_notice(
        &mut self,
        _subject_hex: String,
        _outcome: String,
        _deadline: i64,
        _reason: String,
    ) -> String {
        later()
    }

    fn cancel_notice(&mut self, _subject_hex: String) -> String {
        later()
    }

    fn end_notice_now(&mut self, _subject_hex: String) -> String {
        later()
    }

    fn add_location(&mut self, code: String, label: String, group: String) -> String {
        place(Place::Add {
            code: &code,
            label: &label,
            group: &group,
        })
    }

    fn retire_location(&mut self, code: String, reason: String) -> String {
        place(Place::Retire {
            code: &code,
            reason: &reason,
        })
    }

    fn restore_location(&mut self, code: String, reason: String) -> String {
        place(Place::Restore {
            code: &code,
            reason: &reason,
        })
    }

    fn edit_location(&mut self, code: String, label: String, group: String) -> String {
        place(Place::Edit {
            code: &code,
            label: &label,
            group: &group,
        })
    }

    fn remove_location(&mut self, code: String, reason: String) -> String {
        place(Place::Remove {
            code: &code,
            reason: &reason,
        })
    }

    fn undo_remove_location(&mut self, code: String, reason: String) -> String {
        place(Place::Restore {
            code: &code,
            reason: &reason,
        })
    }

    fn chain_status(&mut self) -> String {
        flush();
        queued(|node, q, _| Ok(ops::status(node, q, now_ms()).to_string())).unwrap_or_else(err)
    }

    fn send_batch(&mut self) -> String {
        let r = queued(|node, q, _| ops::send_batch(node, q, now_ms()));
        flush();
        r.map(|ids| queued_reply(&ids)).unwrap_or_else(err)
    }

    fn report(
        &mut self,
        category: String,
        location: String,
        landmark: String,
        text: String,
    ) -> String {
        publish(Body::Report {
            category,
            location,
            landmark: landmark.trim().into(),
            text: text.trim().into(),
        })
    }

    fn act(
        &mut self,
        issue_hex: String,
        action: String,
        note: String,
        next_step: String,
        eta_h: i64,
    ) -> String {
        let Some(issue) = parse_id(&issue_hex) else {
            return err("bad issue id");
        };
        match action_body(
            issue,
            &action,
            note.trim(),
            next_step.trim(),
            eta_h.clamp(0, 24 * 30) as u32,
        ) {
            Ok(body) => publish(body),
            Err(e) => err(e),
        }
    }

    fn list_issues(&mut self) -> String {
        read(|n| n.issues_json(now())).unwrap_or_else(err)
    }

    fn issue_timeline(&mut self, issue_hex: String) -> String {
        read(|n| n.timeline_json(&issue_hex, now())).unwrap_or_else(err)
    }

    fn community_info(&mut self) -> String {
        let r = (|| {
            let mut g = SHARED.lock().unwrap();
            let sh = g.as_mut().ok_or("module not ready")?;
            let node = sh.node.as_mut().ok_or(NO_COMMUNITY)?;
            node.apply_fetched();
            let mut v: serde_json::Value =
                serde_json::from_str(&node.community_info_json()).map_err(|e| e.to_string())?;
            let (ready, error) = storage::status();
            storage::merge_status(&mut v["storage"], ready, error);
            let q = sh.queue.lock().unwrap();
            v["pending"] = ops::pending_rows(node, &q, now_ms()).into();
            ops::my_rows(node, &q, &mut v);
            // The anchor that this device saw land: the record of the chain has no time, this has.
            if let Some(a) =
                ops::last_anchor(node, &q, v["last_anchor"]["ts"].as_u64().unwrap_or(0))
            {
                v["last_anchor"] = a;
            }
            let peers = sh
                .peers
                .iter()
                .filter(|(_, _, at)| at.elapsed() < PEER_PENDING_FOR);
            v["chain"]["pending_peers"] = peers.map(|(t, k, _)| serde_json::json!({ "tx": hex::encode(&t[..5]), "kind": format!("{k:?}") })).collect::<Vec<_>>().into();
            Ok::<_, String>(v.to_string())
        })();
        r.unwrap_or_else(err)
    }

    fn member_profile(&mut self, key_hex: String) -> String {
        read(|n| n.member_profile_json(&key_hex))
            .and_then(|r| r)
            .unwrap_or_else(err)
    }

    fn checkpoint_now(&mut self) -> String {
        read(|n| n.checkpoint_json()).unwrap_or_else(err)
    }

    fn anchor_now(&mut self) -> String {
        let program = match program_id() {
            Ok(p) => p,
            Err(e) => return err(e),
        };
        // The chain read runs between the two locks: a slow node must not block the other calls.
        let planned = read_with_queue(ops::anchor_plan).and_then(|p| p);
        let r = planned.and_then(|plan| {
            ops::anchor_read(&Gate::from_env(), &program, &plan)?;
            queued(|_, q, _| ops::anchor_push(q, plan, now_ms()))
        });
        flush();
        id_reply(r)
    }

    fn record_anchor(&mut self, heads_json: String, lez_ref: String) -> String {
        publish_with(|n| n.record_anchor(&heads_json, &lez_ref, now()))
    }

    fn meet_list(&mut self) -> String {
        meet_q(|node, m, q, _| {
            let mut v = m.list_json(&node.me(), &node.names, now_ms());
            // The pointer on the chain: the state of the newest write, so the page can say that the backup is findable.
            v["backup"]["pointer"] = q.backup_write(&node.store.community).map_or(
                serde_json::Value::Null,
                |e| serde_json::json!({ "state": e.state_name(), "reason": e.reason }),
            );
            Ok(v.to_string())
        })
        .unwrap_or_else(err)
    }

    fn meet_slots(&mut self, other_hex: String, from_ms: f64, len_min: f64) -> String {
        let r = (|| {
            let (other, from, len) = (
                key_arg(&other_hex)?,
                ms_arg(from_ms)?,
                check_len_ms(mins_arg(len_min)?.saturating_mul(60_000))?,
            );
            meet(|node, m, _| {
                Ok(
                    m.slots_json(&node.me(), &other, from, len, &node.names, now_ms())
                        .to_string(),
                )
            })
        })();
        r.unwrap_or_else(err)
    }

    fn meet_check(&mut self, other_hex: String, start_ms: f64, end_ms: f64) -> String {
        let r = (|| {
            let (other, range) = (key_arg(&other_hex)?, (ms_arg(start_ms)?, ms_arg(end_ms)?));
            meet(|node, m, _| {
                Ok(m.clashes_json(
                    &node.me(),
                    &m.clashes(&node.me(), Some(&other), range, None),
                    &node.names,
                )
                .to_string())
            })
        })();
        r.unwrap_or_else(err)
    }

    fn meet_propose(
        &mut self,
        other_hex: String,
        start_ms: f64,
        end_ms: f64,
        desc: String,
    ) -> String {
        meet_send(
            |node, m| {
                let to = keys_arg(&other_hex)?;
                let (me, members) = (node.me(), node.approved_keys());
                if !members.contains(&me)
                    || to.is_empty()
                    || to.contains(&me)
                    || !to.iter().all(|t| members.contains(t))
                {
                    return Err(
                        "You can meet other members of this community once you are approved."
                            .into(),
                    );
                }
                m.propose(
                    &node.key,
                    &node.store.community,
                    &to,
                    (ms_arg(start_ms)?, ms_arg(end_ms)?),
                    &desc,
                    now_ms(),
                )
            },
            |id| serde_json::json!({ "ok": true, "id": hex::encode(id) }).to_string(),
        )
    }

    fn meet_accept(&mut self, id_hex: String) -> String {
        meet_answer(&id_hex, Act::Accept)
    }

    fn meet_decline(&mut self, id_hex: String) -> String {
        meet_answer(&id_hex, Act::Decline)
    }

    fn meet_cancel(&mut self, id_hex: String) -> String {
        meet_answer(&id_hex, Act::Cancel)
    }

    fn meet_prefs(&mut self, share: i64, lead_min: f64) -> String {
        meet_send(
            |node, m| {
                Ok((
                    (),
                    m.set_prefs(
                        &node.key,
                        share != 0,
                        check_lead_min(mins_arg(lead_min)?)?,
                        now_ms(),
                    ),
                ))
            },
            |()| "ok".into(),
        )
    }

    fn meet_backup(&mut self) -> String {
        meet_job(
            "backing up",
            |node, m| {
                let bytes = m.backup_bytes(&node.key);
                Ok(move |s: &'static storage::LogosStore| {
                    s.upload(&bytes).map(|cid| (cid, sha256(&bytes)))
                })
            },
            |node, m, q, r| {
                // The file is in Storage: its CID goes into our pointer record on the chain (a fee, once a backup).
                let pointer = r
                    .as_ref()
                    .ok()
                    .map(|(cid, sha)| ops::backup_push(node, q, cid, *sha, now_ms()));
                m.backup_done(r.map(|(cid, _)| cid), now_ms());
                if let Some(Err(why)) = pointer {
                    m.job_error = Some(format!("The backup is in Storage, but its pointer was not queued for the chain: {why}"));
                }
            },
        )
    }

    fn chat_start(&mut self) -> String {
        chat::ensure().map_or_else(err, |v| v.to_string())
    }

    fn chat_threads(&mut self) -> String {
        chat::threads().map_or_else(err, |v| v.to_string())
    }

    fn chat_mark_read(&mut self, key_hex: String) -> String {
        chat::mark_read(&key_hex).map_or_else(err, |v| v.to_string())
    }

    fn chat_messages(&mut self, key_hex: String) -> String {
        chat::messages(&key_hex).map_or_else(err, |v| v.to_string())
    }

    fn chat_send(&mut self, key_hex: String, text: String) -> String {
        chat::send(&key_hex, &text).map_or_else(err, |v| v.to_string())
    }

    fn chat_group_create(&mut self, name: String, members_hex: String) -> String {
        keys_arg(&members_hex)
            .and_then(|who| chat::group_create(&name, &who))
            .map_or_else(err, |v| v.to_string())
    }

    fn chat_group_add(&mut self, convo: String, members_hex: String) -> String {
        keys_arg(&members_hex)
            .and_then(|who| chat::group_add(&convo, &who))
            .map_or_else(err, |v| v.to_string())
    }

    fn chat_group_info(&mut self, convo: String) -> String {
        chat::group_info(&convo).map_or_else(err, |v| v.to_string())
    }

    fn chat_group_again(&mut self, convo: String) -> String {
        chat::group_again(&convo).map_or_else(err, |v| v.to_string())
    }

    fn showcase_list(&mut self) -> String {
        read_with_queue(|n, q| ops::showcase_json(n, q).to_string()).unwrap_or_else(err)
    }

    fn showcase_save(&mut self, project_json: String) -> String {
        let r = queued(|node, q, _| ops::showcase_save(node, q, &project_json, now_ms()));
        flush();
        id_reply(r)
    }

    fn showcase_remove(&mut self, id: String) -> String {
        let r = queued(|node, q, _| ops::showcase_remove(node, q, &id, now_ms()));
        flush();
        id_reply(r)
    }

    fn showcase_refresh(&mut self, id: String) -> String {
        let r = queued(|node, q, _| ops::showcase_refresh(node, q, &id, now_ms()));
        flush();
        id_reply(r)
    }

    fn showcase_cover(&mut self, path: String) -> String {
        read(|n| ops::showcase_cover(n, &path))
            .and_then(|r| r)
            .map_or_else(err, |v| v.to_string())
    }

    fn meet_restore(&mut self, cid: String) -> String {
        meet_job(
            "restoring",
            |node, _| {
                let program = program_id()?;
                let (community, me) = (node.store.community, node.account);
                // The chain gives the CID; the typed one is read only when the chain has none. The chain read is slow: it runs on the thread.
                Ok(move |s: &'static storage::LogosStore| {
                    let src =
                        ops::restore_source(&Gate::from_env(), &program, &community, &me, &cid)?;
                    s.download(&src.cid).and_then(|b| src.verify(b))
                })
            },
            |node, m, _, r| m.restore_done(&node.key, r),
        )
    }

    fn on_context_ready(&mut self, ctx: &RustModuleContext) {
        let dir = PathBuf::from(&ctx.instance_persistence_path);
        let dir_for_queue = dir.clone();
        let mut node = persist::load(&dir).unwrap_or_else(|e| {
            eprintln!("pukaar: could not load replica: {e}");
            None
        });
        let queue = Queue::shared(&dir_for_queue);
        if let Some(n) = node.as_mut() {
            wire_chain(n, &dir);
            ops::remember_known(n, &queue.lock().unwrap());
        }
        // No Delivery calls here (see Link): flush() brings the node up on the first poll.
        *SHARED.lock().unwrap() = Some(Shared {
            dir,
            node,
            outbox: vec![],
            last_heads: None,
            last_answer: None,
            link: Link::Down,
            link_error: None,
            send_error: None,
            retry_at: None,
            dirty: false,
            last_save: Instant::now(),
            queue,
            peers: vec![],
            meets: Meetings::default(),
            last_meet: None,
            last_announce_req: None,
            chats: ChatBook::default(),
        });
    }
}

#[no_mangle]
pub extern "Rust" fn logos_module_install() {
    logos_install!(Pukaar);
}

#[cfg(test)]
mod tests {
    use super::{mins_arg, ms_arg};

    #[test]
    fn mins_arg_takes_a_whole_float_and_refuses_the_rest() {
        assert_eq!(mins_arg(45.0), Ok(45));
        assert!(mins_arg(4.5).is_err() && mins_arg(-1.0).is_err() && mins_arg(f64::NAN).is_err());
    }

    #[test]
    fn ms_arg_takes_a_whole_float_past_32_bits() {
        assert_eq!(ms_arg(1_781_234_567_890.0), Ok(1_781_234_567_890));
        assert!(ms_arg(-1.0).is_err() && ms_arg(f64::NAN).is_err());
    }
}
