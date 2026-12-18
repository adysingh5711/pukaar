//! What the module methods do, without the glue: each function checks the request against the cached
//! chain state and the rules, then adds an entry to the write queue. None waits for the chain, Storage
//! or the wallet, and none sends anything: the worker (`queue::tick`) does that. A write that the rules
//! would refuse is refused here, because a failed call costs a fee.
//!
//! Held writes (approvals, role changes, revokes) wait for `send_batch`. The others are queued at once.

use crate::chain::{b58, backup_pda, checkpoint_pda, decode_backup, AccountId};
use crate::checkpoint::checkpoint_now;
use crate::event::{Key, Location, MAX_TEXT};
use crate::fetch::{is_staff, takes_announce};
use crate::joinreq;
use crate::lezkey::{derive_lez_secret, lez_account_id};
use crate::node::{fingerprint, parse_id, people_rows, Node};
use crate::profile::{self, About};
use crate::queue::{
    ApproveReq, Blob, Intent, Prof, ProfReq, Queue, RevokeReq, St, REQUEST_VALID_MS,
};
use crate::rpc::{self, get_account, rank_name, Rpc};
use crate::showcase::{self, Project, MAX_PROJECTS};
use crate::sync::Wire;
use crate::writes::{self, Genesis, PlaceOp};
use ed25519_dalek::SigningKey;
use pukaar_communities_rules::{
    can, request_id, seed, Action, Community, Member, MemberStatus, Rank, Role,
};
use serde_json::{json, Value};

/// The cached chain state that a method checks before it queues a write.
pub struct View {
    pub community: Community,
    pub members: Vec<Member>,
    /// Our rank on the chain.
    pub mine: Option<Rank>,
}

pub fn view(node: &Node) -> Result<View, String> {
    let c = node.chain.as_ref().ok_or("the chain is not connected")?;
    let (community, members) = c.lock().unwrap().snapshot();
    Ok(View {
        community: community.ok_or("the chain has not shown this community yet")?,
        members,
        mine: node.role_now(&node.me()),
    })
}

impl View {
    pub fn rank_of(&self, m: &Member) -> Rank {
        if self.community.is_super(&m.user) {
            Rank::SuperAdmin
        } else {
            m.role.into()
        }
    }

    /// The active member with this Pukaar key.
    pub fn active(&self, key: &Key) -> Result<&Member, String> {
        let on = |m: &&Member| {
            m.pukaar_key == *key && m.status == MemberStatus::Active && m.revoked.is_none()
        };
        self.members
            .iter()
            .find(on)
            .ok_or_else(|| "not an active member of this community".to_string())
    }

    /// Our rank, if the rules let it do `action` on a subject of rank `target`.
    pub fn need(&self, action: Action, target: Option<Rank>) -> Result<Rank, String> {
        let me = self
            .mine
            .ok_or("you are not an approved member of this community")?;
        if can(me, action, target) {
            Ok(me)
        } else {
            Err(format!(
                "not allowed: a {} cannot do this",
                rank_name(me).to_lowercase()
            ))
        }
    }
}

fn reason_text(reason: &str) -> Result<String, String> {
    let r = reason.trim();
    if r.is_empty() {
        return Err("a reason is required".into());
    }
    if r.len() > MAX_TEXT {
        return Err(format!("too long: keep the reason under {MAX_TEXT} bytes"));
    }
    Ok(r.to_string())
}

/// The next profile version: above what we gave out and above what the chain holds for us.
fn next_version(node: &Node, q: &mut Queue) -> u64 {
    let on_chain = node.chain.as_ref().map_or(0, |c| {
        c.lock()
            .unwrap()
            .snapshot()
            .1
            .iter()
            .find(|m| m.user == node.account)
            .map_or(0, |m| m.profile_version)
    });
    q.profile_version = q.profile_version.max(on_chain) + 1;
    q.profile_version
}

/// Held writes of the same kind and subject are replaced by the newer one.
fn drop_held(q: &mut Queue, community: &Key, same: impl Fn(&Intent) -> bool) {
    q.entries
        .retain(|e| !(e.community == *community && e.state == St::Held && same(&e.intent)));
}

// ---- community_create, community_join, set_profile ----

/// The new files of a community that `community_create` uploads, and the ids that come with them.
pub struct NewCommunity {
    pub salt: Key,
    pub community_id: Key,
    /// details.json, places.json and the first keyring (the community key sealed to the creator).
    pub blobs: Vec<Blob>,
}

pub fn new_community(key: &SigningKey, g: &Genesis) -> Result<NewCommunity, String> {
    let me = lez_account_id(&derive_lez_secret(&key.to_bytes()));
    let salt = crate::event::new_key().to_bytes();
    let community_id = seed::community_id(&me, &salt);
    let ring = profile::rotate(
        &community_id,
        &mut Default::default(),
        &[(me, key.verifying_key().to_bytes())],
    )?;
    let blobs = vec![
        Blob::new(g.details.to_bytes()),
        Blob::new(g.places.to_bytes()),
        Blob::new(profile::keyring_to_bytes(&ring)),
    ];
    Ok(NewCommunity {
        salt,
        community_id,
        blobs,
    })
}

/// Queue `create_community`, then the first profile of the admin. Both run on the worker, in this order.
pub fn create_community(
    node: &Node,
    q: &mut Queue,
    ns: NewCommunity,
    admin_name: &str,
    now: u64,
) -> u64 {
    let id = q.push(
        ns.community_id,
        Intent::CreateCommunity {
            salt: ns.salt,
            pukaar_key: node.me(),
        },
        St::Preparing,
        ns.blobs,
        now,
    );
    let version = next_version(node, q);
    q.push(
        ns.community_id,
        Intent::Publish {
            name: admin_name.into(),
            version,
            bio: String::new(),
            experience: String::new(),
            socials: vec![],
            private: false,
        },
        St::Preparing,
        vec![],
        now,
    );
    id
}

/// Sign the join request with both keys and keep it. The caller sends the returned bytes as
/// `Wire::JoinReq`. The first profile (no name) is queued: an admin needs a profile file to approve us.
pub fn join(node: &Node, q: &mut Queue, now: u64) -> (Vec<u8>, u64) {
    let req = joinreq::build(
        &node.key,
        &derive_lez_secret(&node.key.to_bytes()),
        node.store.community,
        now,
        now + REQUEST_VALID_MS,
    )
    .to_vec();
    (q.mine, q.declined) = (Some(req.clone()), false);
    let version = next_version(node, q);
    // A first join has no name. A new request keeps the name and the texts that we know of ourselves.
    let me = node.me();
    let About {
        bio,
        experience,
        socials,
        private,
    } = node.about.get(&me).cloned().unwrap_or_default();
    let name = node.names.get(&me).cloned().unwrap_or_default();
    let id = q.push(
        node.store.community,
        Intent::Publish {
            name,
            version,
            bio,
            experience,
            socials,
            private,
        },
        St::Preparing,
        vec![],
        now,
    );
    (req, id)
}

/// `join_again`: the user cancels the request that waits, or that was declined or spent (a removed member),
/// and sends a new one with a fresh profile file. The old request stays valid on the admin side, but a
/// request of the same key with a higher nonce replaces it there.
pub fn join_again(node: &Node, q: &mut Queue, now: u64) -> Result<(Vec<u8>, u64), String> {
    if node.role_now(&node.me()).is_some() {
        return Err("you have a role in this community already".into());
    }
    Ok(join(node, q, now))
}

/// A join request that the chain used already: its nonce is at or below `last_req_nonce` of the member.
/// The chain refuses it a second time, so it must not show as waiting or be approved.
fn spent(members: &[Member], b: &pukaar_communities_rules::JoinBody) -> bool {
    members
        .iter()
        .any(|m| m.user == b.user_account && m.last_req_nonce >= b.nonce)
}

/// A bio or an experience text: no control characters except a new line, at most `MAX_TEXT` characters.
fn about_text(what: &str, text: &str) -> Result<String, String> {
    let t: String = text
        .chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .collect::<String>()
        .trim()
        .to_string();
    if t.chars().count() > MAX_TEXT {
        return Err(format!(
            "too long: keep the {what} under {MAX_TEXT} characters"
        ));
    }
    Ok(t)
}

pub fn set_profile(
    node: &Node,
    q: &mut Queue,
    display_name: &str,
    about: &About,
    now: u64,
) -> Result<u64, String> {
    let name: String = display_name
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string();
    if name.chars().count() > 64 {
        return Err("too long: keep the name under 64 characters".into());
    }
    let (bio, experience, socials) = (
        about_text("bio", &about.bio)?,
        about_text("experience", &about.experience)?,
        profile::socials(&about.socials)?,
    );
    // O5: readers ignore the own name of a steward, so refuse it here instead of saving a name nobody sees.
    if view(node).is_ok_and(|v| v.mine == Some(Rank::Steward)) {
        return Err(STAFF_NAME.into());
    }
    let version = next_version(node, q);
    Ok(q.push(
        node.store.community,
        Intent::Publish {
            name,
            version,
            bio,
            experience,
            socials,
            private: about.private,
        },
        St::Preparing,
        vec![],
        now,
    ))
}

/// The text when a steward tries to set their own name (O5).
pub const STAFF_NAME: &str = "An admin sets the name of staff. Ask an admin to set your name.";

/// `set_staff_name` (O5): an admin signs the name of a steward or an admin. It is a chain write of one
/// profile pointer, sent at once (it costs one fee, no batch). The old program already takes it.
pub fn set_staff_name(
    node: &Node,
    q: &mut Queue,
    subject_hex: &str,
    name: &str,
    now: u64,
) -> Result<u64, String> {
    let subject = parse_id(subject_hex.trim()).ok_or("bad member key")?;
    let name: String = name
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string();
    if name.is_empty() {
        return Err("a name is required".into());
    }
    if name.chars().count() > 64 {
        return Err("too long: keep the name under 64 characters".into());
    }
    let (v, community) = (view(node)?, node.store.community);
    let m = v.active(&subject)?;
    if !is_staff(&v.community, m) {
        return Err("a resident sets their own name".into());
    }
    let rank = v.rank_of(m);
    v.need(Action::SetProfile, Some(rank))?;
    if rank >= Rank::Admin && m.user != node.account && v.mine != Some(Rank::SuperAdmin) {
        return Err("only a super admin sets the name of another admin".into());
    }
    Ok(push_staff_name(q, community, m, name, now))
}

/// Queue the signed name. A name that did not start yet is replaced. The version is above the chain pointer
/// and above every pointer that waits.
fn push_staff_name(q: &mut Queue, community: Key, m: &Member, name: String, now: u64) -> u64 {
    q.entries.retain(|e| {
        !(e.community == community
            && e.state == St::Preparing
            && matches!(&e.intent, Intent::StaffName { user, .. } if *user == m.user))
    });
    let queued = q
        .entries
        .iter()
        .filter(|e| e.community == community)
        .filter_map(|e| match &e.intent {
            Intent::StaffName { user, version, .. } if *user == m.user => Some(*version),
            Intent::SetProfile { items } => items
                .iter()
                .filter(|i| i.user == m.user)
                .map(|i| i.prof.version)
                .max(),
            _ => None,
        });
    let version = queued.max().unwrap_or(0).max(m.profile_version) + 1;
    q.push(
        community,
        Intent::StaffName {
            user: m.user,
            key: m.pukaar_key,
            name,
            version,
        },
        St::Preparing,
        vec![],
        now,
    )
}

// ---- roles ----

/// `grant_role`: a role change for a member, or an approval for a person with a join request.
pub fn grant(
    node: &Node,
    q: &mut Queue,
    subject_hex: &str,
    role: &str,
    name: &str,
    now: u64,
) -> Result<u64, String> {
    let subject = parse_id(subject_hex.trim()).ok_or("bad member key")?;
    let role = writes::parse_role(role)?;
    let name = name.trim().to_string();
    if role != Role::Resident && name.is_empty() {
        return Err("a steward or admin needs a name".into());
    }
    let (v, community) = (view(node)?, node.store.community);
    if let Ok(m) = v.active(&subject) {
        v.need(Action::SetRole(role), Some(v.rank_of(m)))?;
        if m.role == role {
            return Err("they have this role already".into());
        }
        let user = m.user;
        drop_held(
            q,
            &community,
            |i| matches!(i, Intent::SetRole { items } if items[0].0 == user),
        );
        let id = q.push(
            community,
            Intent::SetRole {
                items: vec![(user, writes::role_code(role))],
            },
            St::Held,
            vec![],
            now,
        );
        // O5: a member who becomes staff needs a name that an admin signs (a demotion to resident keeps the old one).
        if role != Role::Resident {
            // The reader accepts an admin-signed name for any rank, so it can land before the role change.
            push_staff_name(q, community, m, name, now);
        }
        return Ok(id);
    }
    let (body, request) = q
        .request_for(&subject, now)
        .ok_or("no join request from this person, or it expired: ask them to join again")?;
    if spent(&v.members, &body) {
        return Err("no new join request from this person: ask them to join again".into());
    }
    v.need(Action::Approve(role), None)?;
    // The approval opens the file of the joiner, so we must hold its bytes now (Delivery or the fetcher
    // brought them): the write thread never waits for a remote Storage node.
    let arrived = node.fetched.as_ref().is_some_and(|f| {
        let f = f.lock().unwrap();
        f.announce_of(&subject)
            .is_some_and(|a| f.cached(&a.cid, &a.sha256).is_some())
    });
    if !arrived {
        return Err("This person's profile has not arrived yet. Try again in a minute.".into());
    }
    drop_held(
        q,
        &community,
        |i| matches!(i, Intent::Approve { items, .. } if items[0].request == request),
    );
    // O5: for a steward or an admin, `prepare_approve` signs this name into the profile file.
    let item = ApproveReq {
        request,
        role: writes::role_code(role),
        name,
        profile: None,
    };
    Ok(q.push(
        community,
        Intent::Approve {
            roster_len: 0,
            items: vec![item],
        },
        St::Held,
        vec![],
        now,
    ))
}

/// `revoke_role`: the reason text goes to details.json, its hash to the chain, at `send_batch`.
pub fn revoke(
    node: &Node,
    q: &mut Queue,
    subject_hex: &str,
    reason: &str,
    now: u64,
) -> Result<u64, String> {
    let subject = parse_id(subject_hex.trim()).ok_or("bad member key")?;
    let reason = reason_text(reason)?;
    let (v, community) = (view(node)?, node.store.community);
    let m = v.active(&subject)?;
    v.need(Action::Revoke, Some(v.rank_of(m)))?;
    let user = m.user;
    drop_held(
        q,
        &community,
        |i| matches!(i, Intent::Revoke { items } if items[0].user == user),
    );
    let item = RevokeReq {
        user,
        key: subject,
        reason,
    };
    Ok(q.push(
        community,
        Intent::Revoke { items: vec![item] },
        St::Held,
        vec![],
        now,
    ))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SuperKind {
    Add,
    Remove,
    Transfer,
}

pub fn super_admin(
    node: &Node,
    q: &mut Queue,
    subject_hex: &str,
    kind: SuperKind,
    now: u64,
) -> Result<u64, String> {
    let subject = parse_id(subject_hex.trim()).ok_or("bad member key")?;
    let v = view(node)?;
    let m = v.active(&subject)?;
    let action = match kind {
        SuperKind::Add => Action::SuperAdminAdd,
        SuperKind::Remove => Action::SuperAdminRemove,
        SuperKind::Transfer => Action::SuperAdminTransfer,
    };
    v.need(action, Some(v.rank_of(m)))?;
    let intent = match kind {
        SuperKind::Add if v.community.super_admins.iter().all(Option::is_some) => {
            return Err("two super admins already, the most allowed".into())
        }
        SuperKind::Add => Intent::SuperAdd(m.user),
        SuperKind::Remove if m.user == node.account => {
            return Err("you cannot remove yourself: hand your place over instead".into())
        }
        SuperKind::Remove => Intent::SuperRemove(m.user),
        SuperKind::Transfer => Intent::SuperTransfer(m.user),
    };
    Ok(q.push(node.store.community, intent, St::Queued, vec![], now))
}

// ---- anchor ----

/// What `anchor` found out before it asks the chain: the record state that it would write.
pub struct AnchorPlan {
    pub community: Key,
    pub heads_root: Key,
    pub n_events: u64,
    /// Our Pukaar key: the member record must hold it.
    pub signer: Key,
}

/// `anchor_now`, step 1 (no network): any active member may anchor. The root is computed from the events that
/// this device holds now. A root that waits or runs already is refused.
pub fn anchor_plan(node: &Node, q: &Queue) -> Result<AnchorPlan, String> {
    view(node)?.need(Action::Anchor, None)?;
    let cp = checkpoint_now(&node.store, &node.key);
    if cp.heads_root == [0; 32] {
        return Err("There is nothing to anchor yet: the record has no events.".into());
    }
    let plan = AnchorPlan {
        community: node.store.community,
        heads_root: cp.heads_root,
        n_events: cp.n_events,
        signer: node.me(),
    };
    if q.open(&plan.community).any(|e| matches!(&e.intent, Intent::Anchor { heads_root, .. } if *heads_root == plan.heads_root)) {
        return Err("This record is being anchored already. Wait for it to land.".into());
    }
    Ok(plan)
}

/// Step 2: read the record of this root. It is write-once, and a failed call costs about 4 M lepta, so a root
/// that is on the chain already is refused here, before anything is paid. A failed read refuses too.
pub fn anchor_read(rpc: &dyn Rpc, program: &AccountId, plan: &AnchorPlan) -> Result<(), String> {
    let at = checkpoint_pda(program, &plan.community, &plan.heads_root);
    let held = get_account(rpc, program, &at)
        .map_err(|e| format!("Could not read the chain, so nothing was sent: {e}"))?;
    if held.is_empty() {
        return Ok(());
    }
    Err("This record is already anchored. Nothing was sent and nothing was paid. It can be anchored again after someone adds an event.".into())
}

/// Step 3: queue the write. The worker reads the record once more and checks the balance before it signs.
pub fn anchor_push(q: &mut Queue, plan: AnchorPlan, now: u64) -> Result<u64, String> {
    if q.open(&plan.community).any(|e| matches!(&e.intent, Intent::Anchor { heads_root, .. } if *heads_root == plan.heads_root)) {
        return Err("This record is being anchored already. Wait for it to land.".into());
    }
    Ok(q.push(
        plan.community,
        Intent::Anchor {
            heads_root: plan.heads_root,
            n_events: plan.n_events,
            signer: plan.signer,
        },
        St::Queued,
        vec![],
        now,
    ))
}

/// The three steps in one call (the module runs them apart, so that no lock is held during the chain read).
pub fn anchor(
    node: &Node,
    q: &mut Queue,
    rpc: &dyn Rpc,
    program: &AccountId,
    now: u64,
) -> Result<u64, String> {
    let plan = anchor_plan(node, q)?;
    anchor_read(rpc, program, &plan)?;
    anchor_push(q, plan, now)
}

/// `community_info.last_anchor`: the anchor that this device saw land, when it is newer than the one in the record
/// (`older_ts`, unix seconds). The record of the chain has no block and no time: `block` and `ts` are those of
/// the read that first showed it.
pub fn last_anchor(node: &Node, q: &Queue, older_ts: u64) -> Option<Value> {
    let a = q
        .last_anchor
        .as_ref()
        .filter(|a| a.community == node.store.community && a.at_ms / 1000 > older_ts)?;
    Some(json!({
        "ts": a.at_ms / 1000, "block": a.block, "tx": a.tx, "by": hex::encode(node.me()), "by_name": node.names.get(&node.me()),
        "events_covered": a.n_events, "reproducible": true, "root": hex::encode(a.heads_root),
    }))
}

// ---- backup pointer ----

/// Queue the pointer write for a backup that is in Storage already: any active member may. A newer backup goes
/// behind an older open one, and the last one wins on the chain.
pub fn backup_push(
    node: &Node,
    q: &mut Queue,
    cid: &str,
    sha: Key,
    now: u64,
) -> Result<u64, String> {
    view(node)?.need(Action::Anchor, None)?; // the rule of `set_backup` is the one of `anchor`: any active member
    Ok(q.push(
        node.store.community,
        Intent::Backup {
            cid: cid.into(),
            sha,
        },
        St::Queued,
        vec![],
        now,
    ))
}

/// The file that a restore asks Storage for, with the SHA-256 that the chain holds for it (none for a typed CID).
#[derive(Debug, PartialEq, Eq)]
pub struct BackupSource {
    pub cid: String,
    pub sha: Option<Key>,
}

impl BackupSource {
    /// The downloaded bytes, when they are the ones that the chain points to.
    pub fn verify(&self, bytes: Vec<u8>) -> Result<Vec<u8>, String> {
        match self.sha {
            Some(sha) if crate::event::sha256(&bytes) != sha => {
                Err("The file in Storage does not match the SHA-256 on the chain.".into())
            }
            _ => Ok(bytes),
        }
    }
}

/// The CID of our latest backup: the pointer on the chain first. A typed CID is the fallback when the chain holds
/// no pointer or cannot be read.
pub fn restore_source(
    rpc: &dyn Rpc,
    program: &AccountId,
    community: &Key,
    me: &AccountId,
    typed: &str,
) -> Result<BackupSource, String> {
    let typed = typed.trim();
    let fallback = |why: String| {
        if typed.is_empty() {
            Err(why)
        } else {
            Ok(BackupSource {
                cid: typed.into(),
                sha: None,
            })
        }
    };
    match get_account(rpc, program, &backup_pda(program, community, me)).and_then(|d| if d.is_empty() { Ok(None) } else { decode_backup(&d).map(Some) }) {
        Ok(Some(p)) => Ok(BackupSource { cid: p.cid, sha: Some(p.sha256) }),
        Ok(None) => fallback("The chain holds no backup of yours yet, so there is no backup to restore. If you have a CID, type it.".into()),
        Err(e) => fallback(format!("Could not read the chain to find your backup: {e}. If you have a CID, type it.")),
    }
}

// ---- places ----

/// A request of the place methods.
pub enum Place<'a> {
    Add {
        code: &'a str,
        label: &'a str,
        group: &'a str,
    },
    Edit {
        code: &'a str,
        label: &'a str,
        group: &'a str,
    },
    Retire {
        code: &'a str,
        reason: &'a str,
    },
    Restore {
        code: &'a str,
        reason: &'a str,
    },
    /// Only for a place that no report ever named.
    Remove {
        code: &'a str,
        reason: &'a str,
    },
}

fn known_place(node: &Node, code: &str) -> Result<(), String> {
    node.locations
        .iter()
        .find(|l| l.code == code)
        .map(|_| ())
        .ok_or_else(|| format!("no active location {code}"))
}

/// An admin changes `places.json`. The worker applies the edit to the newest file in Storage and
/// queues `set_places`, so two quick edits both survive.
pub fn place_edit(node: &Node, q: &mut Queue, req: Place, now: u64) -> Result<u64, String> {
    view(node)?.need(Action::SetCommunity, None)?;
    let loc = |code: &str, label: &str, group: &str| Location {
        code: code.trim().into(),
        label: label.trim().into(),
        group: group.trim().into(),
    };
    let op = match req {
        Place::Add { code, label, group } => {
            let l = loc(code, label, group);
            writes::check_place(&l)?;
            if node.locations.iter().any(|x| x.code == l.code) {
                return Err(format!("location code {} is used already", l.code));
            }
            PlaceOp::Add(l)
        }
        Place::Edit { code, label, group } => {
            known_place(node, code.trim())?;
            PlaceOp::Edit(loc(code, label, group))
        }
        Place::Retire { code, reason } => {
            let code = code.trim();
            reason_text(reason)?;
            known_place(node, code)?;
            let open = node.state().open_issues_at(code);
            if open > 0 {
                return Err(format!(
                    "{code} has {open} open issue{}",
                    if open == 1 { "" } else { "s" }
                ));
            }
            PlaceOp::Retire(code.into())
        }
        Place::Restore { code, reason } => {
            reason_text(reason)?;
            PlaceOp::Restore(code.trim().into())
        }
        Place::Remove { code, reason } => {
            let code = code.trim();
            reason_text(reason)?;
            known_place(node, code)?;
            if node.state().issues.values().any(|i| i.location == code) {
                return Err(format!("{code} has had reports: retire it instead"));
            }
            PlaceOp::Retire(code.into())
        }
    };
    Ok(q.push(
        node.store.community,
        Intent::Places { ops: vec![op] },
        St::Preparing,
        vec![],
        now,
    ))
}

// ---- showcase ----

/// Why a member who waits for approval (or was removed) cannot add projects.
pub const SHOWCASE_MEMBERS_ONLY: &str =
    "Only approved members can add projects. An admin has not approved you yet.";
/// GitHub is asked again for one project at most this often.
pub const REFRESH_EVERY_MS: u64 = 10 * 60 * 1000;

/// Our newest list: the newest showcase job that did not fail, or the file that the fetchers read.
pub fn own_showcase(node: &Node, q: &Queue) -> (u64, Vec<Project>) {
    let read = node
        .showcase
        .get(&node.account)
        .filter(|s| s.author == node.me())
        .map(|s| (s.version, s.projects.clone()));
    let jobs = q
        .entries
        .iter()
        .filter(|e| e.community == node.store.community && e.state != St::Rejected)
        .filter_map(|e| match &e.intent {
            Intent::PublishShowcase {
                version, projects, ..
            } => Some((*version, projects.clone())),
            _ => None,
        });
    read.into_iter()
        .chain(jobs)
        .max_by_key(|(v, _)| *v)
        .unwrap_or_default()
}

/// Queue a new version of the whole list. A job that has not asked GitHub yet is replaced, and this one asks for it.
/// A cover that is not in Storage yet goes with its bytes: from `blobs` (a picked cover), or from the job that held them.
fn push_showcase(
    node: &Node,
    q: &mut Queue,
    projects: Vec<Project>,
    mut fetch: Vec<String>,
    mut blobs: Vec<Blob>,
    now: u64,
) -> Result<u64, String> {
    view(node)?
        .active(&node.me())
        .map_err(|_| SHOWCASE_MEMBERS_ONLY.to_string())?;
    let projects = showcase::check(&showcase::Body { projects })?.projects;
    let community = node.store.community;
    let sha = |b: &Blob| hex::encode(crate::event::sha256(&b.bytes));
    let pending: Vec<&str> = projects
        .iter()
        .filter_map(|p| p.image.as_ref())
        .filter(|i| i.cid.is_empty())
        .map(|i| i.sha256.as_str())
        .collect();
    let held = q
        .entries
        .iter()
        .filter(|e| e.community == community && matches!(e.intent, Intent::PublishShowcase { .. }))
        .flat_map(|e| &e.blobs);
    let carry: Vec<Blob> = held
        .filter(|b| pending.contains(&sha(b).as_str()) && !blobs.iter().any(|x| x.bytes == b.bytes))
        .map(|b| Blob::new(b.bytes.clone()))
        .collect();
    blobs.extend(carry);
    q.entries.retain(|e| match &e.intent {
        // `fetch` is emptied once GitHub was asked: a job with a picked cover in `blobs` is replaced too.
        Intent::PublishShowcase { fetch: f, .. }
            if e.community == community && e.state == St::Preparing && !f.is_empty() =>
        {
            fetch.extend(
                f.iter()
                    .filter(|id| projects.iter().any(|p| p.id == **id))
                    .cloned(),
            );
            false
        }
        _ => true,
    });
    let announced = node
        .fetched
        .as_ref()
        .and_then(|f| f.lock().unwrap().showcase_announce_of(&node.me()))
        .map_or(0, |a| a.version);
    q.showcase_version = q
        .showcase_version
        .max(own_showcase(node, q).0)
        .max(announced)
        + 1;
    fetch.dedup();
    Ok(q.push(
        community,
        Intent::PublishShowcase {
            version: q.showcase_version,
            projects,
            fetch,
        },
        St::Preparing,
        blobs,
        now,
    ))
}

/// `showcase_save`: add a project (no `id`) or change one of ours. GitHub is asked when the repository is new or changed.
/// `cover_path` is a local image that becomes the cover (GitHub's card never replaces it); `github_cover` drops it and
/// asks GitHub for the card again. Without either, an edit keeps the cover that the project has.
pub fn showcase_save(node: &Node, q: &mut Queue, json: &str, now: u64) -> Result<u64, String> {
    #[derive(serde::Deserialize)]
    struct Form {
        #[serde(default)]
        id: String,
        name: String,
        #[serde(default)]
        tagline: String,
        #[serde(default)]
        description: String,
        #[serde(default)]
        repo: String,
        #[serde(default)]
        links: Vec<showcase::Link>,
        #[serde(default)]
        cover_path: String,
        #[serde(default)]
        github_cover: bool,
    }
    let f: Form = serde_json::from_str(json)
        .map_err(|_| "a project needs a name, and links as [kind, address] pairs".to_string())?;
    let cover = (!f.cover_path.trim().is_empty())
        .then(|| showcase::read_cover(&f.cover_path))
        .transpose()?;
    let (_, mut list) = own_showcase(node, q);
    let repo = showcase::parse_repo(&f.repo)?;
    let links = f
        .links
        .iter()
        .filter(|(_, u)| !u.trim().is_empty())
        .cloned()
        .collect();
    let edit = Project {
        name: f.name,
        tagline: f.tagline,
        description: f.description,
        repo: repo.clone(),
        links,
        ..Default::default()
    };
    let n = list.len();
    let (p, ask) = match list.iter_mut().find(|p| !f.id.is_empty() && p.id == f.id) {
        Some(p) => {
            let changed = p.repo != repo;
            // What we fetched (and the cover) stays: the form has only what the member typed.
            (p.name, p.tagline, p.description, p.repo, p.links) = (
                edit.name,
                edit.tagline,
                edit.description,
                edit.repo,
                edit.links,
            );
            if changed {
                // Another repository: what we fetched for the old one goes, but not a cover the member picked.
                (p.about, p.readme, p.fetched_ms, p.fetch_error) =
                    (String::new(), String::new(), 0, None);
            }
            if f.github_cover || (changed && !p.cover_custom) {
                (p.image, p.cover_custom) = (None, false);
            }
            (p, changed || f.github_cover)
        }
        None if !f.id.is_empty() => return Err("no such project of yours".into()),
        None if n >= MAX_PROJECTS => {
            return Err(format!(
                "You have {MAX_PROJECTS} projects, the most allowed. Remove one to add another."
            ))
        }
        None => {
            list.push(Project {
                id: showcase::new_id(),
                ..edit
            });
            (list.last_mut().expect("just pushed"), true)
        }
    };
    let fetch = if ask && !repo.is_empty() {
        vec![p.id.clone()]
    } else {
        vec![]
    };
    let mut blobs = vec![];
    if let Some((bytes, mime)) = cover {
        let sha256 = hex::encode(crate::event::sha256(&bytes));
        (p.image, p.cover_custom) = (
            Some(showcase::Image {
                cid: String::new(),
                sha256,
                mime: mime.into(),
            }),
            true,
        );
        blobs.push(Blob::new(bytes));
    }
    push_showcase(node, q, list, fetch, blobs, now)
}

/// `showcase_remove`: the list without this project. The last one gone publishes an empty list.
pub fn showcase_remove(node: &Node, q: &mut Queue, id: &str, now: u64) -> Result<u64, String> {
    let (_, mut list) = own_showcase(node, q);
    let n = list.len();
    list.retain(|p| p.id != id);
    if list.len() == n {
        return Err("no such project of yours".into());
    }
    push_showcase(node, q, list, vec![], vec![], now)
}

/// `showcase_refresh`: ask GitHub again for one project, at most once per `REFRESH_EVERY_MS`.
pub fn showcase_refresh(node: &Node, q: &mut Queue, id: &str, now: u64) -> Result<u64, String> {
    let (_, list) = own_showcase(node, q);
    let p = list
        .iter()
        .find(|p| p.id == id)
        .ok_or("no such project of yours")?;
    if p.repo.is_empty() {
        return Err("This project has no GitHub repository.".into());
    }
    if now.saturating_sub(p.fetched_ms) < REFRESH_EVERY_MS {
        return Err("This project was refreshed less than 10 minutes ago. Try again later.".into());
    }
    let id = p.id.clone();
    push_showcase(node, q, list, vec![id], vec![], now)
}

/// `showcase_list`: our projects first, then those of the other members. A cover is `covers/<cid>`, a path that the
/// page resolves in its own plugin folder (`showcase::covers_dir`), or null while it has not arrived.
pub fn showcase_json(node: &Node, q: &Queue) -> Value {
    let me = node.me();
    let (_, mine) = own_showcase(node, q);
    let others = || {
        node.showcase
            .iter()
            .filter(|(u, _)| **u != node.account)
            .flat_map(|(u, s)| s.projects.iter().map(move |p| (p, s.author, *u)))
    };
    let images: Vec<&showcase::Image> = mine
        .iter()
        .chain(others().map(|(p, ..)| p))
        .filter_map(|p| p.image.as_ref())
        .collect();
    let shown = node.fetched.as_ref().map_or_else(Vec::new, |f| {
        let f = f.lock().unwrap();
        let Some(dir) = f.dir().and_then(showcase::covers_dir) else {
            return vec![];
        };
        let sha = |cid: &str| {
            images
                .iter()
                .find(|i| i.cid == cid)
                .and_then(|i| hex::decode(&i.sha256).ok()?.try_into().ok())
        };
        let cids: Vec<&str> = images.iter().map(|i| i.cid.as_str()).collect();
        showcase::sync_covers(&dir, &cids, |cid| f.cached(cid, &sha(cid)?))
    });
    let cover = |p: &Project| {
        p.image
            .as_ref()
            .filter(|i| shown.contains(&i.cid))
            .map(|i| format!("covers/{}", i.cid))
    };
    let row = |p: &Project, author: &Key, user: &Key| {
        let mut v = json!(p);
        v["image_url"] = cover(p).into();
        v["image_cid"] = p.image.as_ref().map(|i| i.cid.clone()).into();
        v["author"] = hex::encode(author).into();
        v["author_name"] = node.names.get(author).cloned().into();
        v["account"] = b58(user).into();
        v["own"] = (*author == me).into();
        v
    };
    let projects: Vec<Value> = mine
        .iter()
        .map(|p| row(p, &me, &node.account))
        .chain(others().map(|(p, a, u)| row(p, &a, &u)))
        .collect();
    let open = |e: &&crate::queue::Entry| {
        e.community == node.store.community && matches!(e.intent, Intent::PublishShowcase { .. })
    };
    let last = q.entries.iter().rfind(open);
    let member = view(node).is_ok_and(|v| v.active(&me).is_ok());
    json!({
        "community": node.config.name, "projects": projects, "mine": mine.len(), "max": MAX_PROJECTS,
        "can_add": member && mine.len() < MAX_PROJECTS, "why": if member { Value::Null } else { SHOWCASE_MEMBERS_ONLY.into() },
        "saving": last.is_some_and(|e| !matches!(e.state, St::Done | St::Rejected)),
        "error": last.filter(|e| e.state == St::Rejected).and_then(|e| e.reason.clone()),
    })
}

/// `showcase_cover`: check a file picked in the form, as `showcase_save` would, and copy it where the page can show it.
/// `{"ok":true,"image_url":"covers/preview-…"}` (null when this host has no plugin folder), or the error for the form.
pub fn showcase_cover(node: &Node, path: &str) -> Result<Value, String> {
    let dir = node
        .fetched
        .as_ref()
        .and_then(|f| f.lock().unwrap().dir().and_then(showcase::covers_dir));
    let url = match dir {
        Some(d) => Some(format!("covers/{}", showcase::preview_cover(&d, path)?)),
        None => showcase::read_cover(path).map(|_| None)?,
    };
    Ok(json!({ "ok": true, "image_url": url }))
}

// ---- batches and status ----

/// The profile files that members announced and the chain does not point to yet.
pub fn refresh_items(node: &Node, q: &Queue) -> Vec<ProfReq> {
    let (Some(c), Some(f)) = (&node.chain, &node.fetched) else {
        return vec![];
    };
    let (Some(v_community), members) = c.lock().unwrap().snapshot() else {
        return vec![];
    };
    let announces = f.lock().unwrap().announces();
    let open: Vec<([u8; 32], u64)> = q
        .open(&node.store.community)
        .filter_map(|e| match &e.intent {
            Intent::SetProfile { items } => Some(
                items
                    .iter()
                    .map(|i| (i.user, i.prof.version))
                    .collect::<Vec<_>>(),
            ),
            _ => None,
        })
        .flatten()
        .collect();
    members
        .iter()
        .filter(|m| m.status == MemberStatus::Active && m.revoked.is_none())
        .filter(|m| takes_announce(&v_community, m)) // O5: a steward's name comes from an admin, not from an announce
        .filter_map(|m| {
            let a = announces
                .iter()
                .find(|a| a.author == m.pukaar_key && a.version > m.profile_version)?;
            let item = ProfReq {
                user: m.user,
                prof: Prof {
                    cid: a.cid.clone(),
                    sha: a.sha256,
                    version: a.version,
                },
            };
            (!open.contains(&(m.user, a.version))).then_some(item)
        })
        .collect()
}

/// `send_batch`: batches of 10 from the held writes and the refreshes. Admin only.
pub fn send_batch(node: &Node, q: &mut Queue, now: u64) -> Result<Vec<u64>, String> {
    view(node)?.need(Action::SetProfile, None)?;
    let refreshes = refresh_items(node, q);
    let ids = q.make_batches(&node.store.community, refreshes, now);
    if ids.is_empty() {
        return Err("nothing waits for a batch".into());
    }
    Ok(ids)
}

/// `reject_join`: hide the join request of a person and tell them. It writes nothing to the chain and
/// costs no fee. Returns the `Wire::JoinDecline` bytes for the community channel.
pub fn reject(node: &Node, q: &mut Queue, subject_hex: &str, now: u64) -> Result<Vec<u8>, String> {
    let subject = parse_id(subject_hex.trim()).ok_or("bad member key")?;
    view(node)?.need(Action::Approve(Role::Resident), None)?;
    let (_, request) = q
        .request_for(&subject, now)
        .ok_or("no join request from this person, or it expired")?;
    if q.is_queued_approval(&node.store.community, &subject) {
        return Err(
            "an approval for this person waits to be sent: it cannot be rejected now".into(),
        );
    }
    let id = request_id(
        request
            .as_slice()
            .try_into()
            .map_err(|_| "bad join request")?,
    );
    q.reject(id);
    let sig = joinreq::sign_decline(&node.key, &node.store.community, &id);
    Ok(Wire::JoinDecline {
        community: node.store.community,
        request_id: id,
        admin: node.me(),
        sig,
    }
    .encode())
}

/// A `Wire::JoinDecline` from Delivery. It counts only for the request that we sent, from an active admin
/// of this community, with a good signature. Anything else is ignored, so a stranger or a replay changes
/// nothing, and the check costs one signature at most. True when we accepted it.
pub fn on_decline(
    node: &Node,
    q: &mut Queue,
    community: &Key,
    request_id: &Key,
    admin: &Key,
    sig: &[u8],
) -> bool {
    let ours = *community == node.store.community && q.mine_id() == Some(*request_id);
    let by_admin = || node.role_now(admin).is_some_and(|r| r >= Rank::Admin);
    if !(ours && by_admin() && joinreq::check_decline(admin, community, request_id, sig)) {
        return false;
    }
    (q.mine, q.declined) = (None, true);
    q.save();
    true
}

/// Is our join request still waiting? The chain keeps the nonce of the last request that it used
/// (`last_req_nonce`): a request at or below it is spent. An approved and later removed member must
/// see the removal, not "request sent".
pub fn request_waits(node: &Node, q: &Queue) -> bool {
    let Some(nonce) = q.mine_nonce() else {
        return false;
    };
    let used = node
        .chain
        .as_ref()
        .and_then(|c| {
            c.lock()
                .unwrap()
                .snapshot()
                .1
                .into_iter()
                .find(|m| m.user == node.account)
        })
        .map_or(0, |m| m.last_req_nonce);
    nonce > used
}

/// How long a join request still holds, in plain words: "45 min", "23 h", "2 d". Empty when it is over.
pub fn left_text(until_ms: u64, now_ms: u64) -> String {
    let s = until_ms.saturating_sub(now_ms) / 1000;
    match s {
        0 => String::new(),
        1..=3599 => format!("{} min", s.div_ceil(60)),
        3600..=172_799 => format!("{} h", s / 3600),
        _ => format!("{} d", s / 86_400),
    }
}

/// `my_identity.pending` of a user without a role, and when our request stops being valid (ms): "requested"
/// while it holds, "expired" after `valid_until` (an admin no longer sees it: the user sends it again),
/// "declined" when an admin turned it down. `None` when no request is out.
pub fn my_pending(node: &Node, q: &Queue, now_ms: u64) -> Option<(&'static str, Option<u64>)> {
    if request_waits(node, q) {
        let until = q.mine_valid_until();
        return Some((
            if until.is_some_and(|u| u <= now_ms) {
                "expired"
            } else {
                "requested"
            },
            until,
        ));
    }
    q.declined.then_some(("declined", None))
}

/// `my_identity.name`: what the readers hold, else the name of our newest profile write that has not failed.
/// The typed name of a new community or a join shows before the file is out and read back, and after a restart
/// before Storage brings it again. A steward's own name does not count (O5): only the name an admin signs.
#[must_use]
pub fn my_name(node: &Node, q: &Queue) -> Option<String> {
    let me = node.me();
    if let Some(n) = node.names.get(&me) {
        return Some(n.clone());
    }
    if node.role_now(&me) == Some(Rank::Steward) {
        return None;
    }
    q.entries
        .iter()
        .rev()
        .filter(|e| e.community == node.store.community && e.state != St::Rejected)
        .find_map(|e| match &e.intent {
            Intent::Publish { name, .. } => Some(name.trim()),
            _ => None,
        })
        .filter(|n| !n.is_empty())
        .map(str::to_owned)
}

/// `community_info`: our own People rows take `my_name` too, so the typed name shows before Storage reads it
/// back. Our own name counts as signed by an admin when we are one, as the read-back marks it (O5).
pub fn my_rows(node: &Node, q: &Queue, info: &mut Value) {
    let me = node.me();
    if node.names.contains_key(&me) {
        return; // the rows hold the name read back and its mark
    }
    let Some(name) = my_name(node, q) else { return };
    let by_admin = node.role_now(&me).is_some_and(|r| r >= Rank::Admin);
    let me = hex::encode(me);
    for row in people_rows(info).filter(|r| r["key"] == me.as_str()) {
        row["name"] = name.as_str().into();
        row["name_signed_by_admin"] = by_admin.into();
    }
}

/// Tell the chain cache about the accounts that the queue knows, so it reads them again after a restart.
pub fn remember_known(node: &Node, q: &Queue) {
    let Some(c) = &node.chain else { return };
    let mut c = c.lock().unwrap();
    for a in q.accounts(&node.store.community) {
        c.hint(a, None);
    }
}

/// `chain_status`. `reason` is plain text, not an error: why we hold no community key, or null.
pub fn status(node: &Node, q: &Queue, now_ms: u64) -> Value {
    let mut v = q.status_json(&node.store.community, now_ms);
    let refresh = refresh_items(node, q);
    v["refresh_waiting"] = refresh.len().into();
    // The profile refreshes that wait: they are no queue entries yet, so they are listed here.
    v["refresh_changes"] = refresh
        .iter()
        .map(|i| json!({ "account": b58(&i.user), "what": "Profile refreshed" }))
        .collect::<Vec<_>>()
        .into();
    // The native balance of our account (lepta, null until the first read) and the two limits of the guard.
    v["balance_lepta"] = node
        .chain
        .as_ref()
        .and_then(|c| c.lock().unwrap().balance)
        .map(|b| b as u64)
        .into();
    v["floor_lepta"] = (rpc::FLOOR_LEPTA as u64).into();
    v["low_lepta"] = (rpc::LOW_LEPTA as u64).into();
    v["account"] = b58(&node.account).into();
    let me = node.me();
    let removed = node
        .chain
        .as_ref()
        .is_some_and(|c| c.lock().unwrap().revocation_of(&me, &node.names).is_some());
    v["reason"] = match (node.role_now(&me), removed) {
        (Some(_), _) => Value::Null,
        (None, true) => "Your role was removed. You can read the board, but not the names and profiles of members.".into(),
        (None, false) => "An admin has not approved you yet. Names and profiles of members stay hidden until then.".into(),
    };
    v
}

/// `community_info.pending`: the join requests that wait for an admin.
pub fn pending_rows(node: &Node, q: &Queue, now: u64) -> Vec<Value> {
    let members = node
        .chain
        .as_ref()
        .map_or_else(Vec::new, |c| c.lock().unwrap().snapshot().1);
    q.requests(&node.me(), now)
        .into_iter()
        .filter(|b| node.role_now(&b.pukaar_ed_pk).is_none() && !spent(&members, b))
        .map(|b| {
            json!({
                "key": hex::encode(b.pukaar_ed_pk), "fingerprint": fingerprint(&b.pukaar_ed_pk),
                "name": node.names.get(&b.pukaar_ed_pk), "account": b58(&b.user_account),
                "queued": q.is_queued_approval(&node.store.community, &b.pukaar_ed_pk),
                // When the request stops being valid (unix seconds) and the time left in words.
                "valid_until": b.valid_until_ms / 1000, "left": left_text(b.valid_until_ms, now),
            })
        })
        .collect()
}

#[cfg(test)]
mod tests;
