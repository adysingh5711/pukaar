//! Thin adapter: the rules live in `pukaar_communities_rules`. Build with ../build.sh, never `cargo build`.
//!
//! LEZ v0.4 actor model. A transaction sends one borsh `Instruction` as its root message to the
//! signer's own actor of this program, `Actor(signer, program)`, which it declares `Signer`. The root
//! checks the call, stashes the claimed `now_ms` in its own actor state, asks the clock for the time,
//! then sends one borsh `Effect` to each record actor `Actor(pda, program)`, with that PDA's seed.
//! The clock's reply checks the claim and clears the stash; each record actor runs `apply_effect` on
//! its own state. A panic anywhere fails the whole transaction.
//!
//! Every actor a call reaches must be declared public (`Authority::None` unless noted):
//!   every call    Actor(signer, program) Signer, `clock_core::clock_actor()`
//!   anchor        + signer Member, checkpoint
//!   create_community   + Community, creator Member
//!   set_details, set_places, set_keyring, super_admin_remove
//!                 + Community, signer Member
//!   set_backup    + signer Member, backup pointer
//!   approve_batch, set_role_batch, revoke_batch, set_profile_batch
//!                 + Community, signer Member, one Member per target
//!   super_admin_add, super_admin_transfer: + Community, signer Member, target Member
//! Probe (feature `probe` only, never in a release build): the root, the clock if flagged, then
//! `n_members` member PDAs. The fee payer co-signs outside these actors.

use clock_core::{Message as Clock, Reply, clock_actor};
use lee_core::{
    account::{AccountId, Actor as LezActor},
    program::{PdaSeed, ReceiveInput, Response, SyncMessage},
};
use pukaar_communities_rules::*;

#[cfg(test)]
mod tests;

lee_core::actor_entrypoint!(raw handle);

fn handle(input: &ReceiveInput) -> Response {
    match input.from {
        None => root(input, borsh::from_slice(&input.message).expect("instruction must decode")),
        Some(from) if from == clock_actor() => clock_reply(input),
        Some(_) if input.from_own_program() => record(input),
        // A chained call from another program could act with the signer's grant: refused.
        Some(_) => panic!("plan: a call from another program is refused"),
    }
}

/// A record actor: the effect that the root of this program sent it, on its own state.
fn record(input: &ReceiveInput) -> Response {
    assert!(input.is_authorized(), "record: no PDA grant");
    let effect: Effect = borsh::from_slice(&input.message).expect("effect must decode");
    match apply_effect(&effect, &input.pre_state).unwrap_or_else(|e| panic!("apply: {e}")) {
        Some(post) => Response::set_state(post),
        None => Response::keep_state(),
    }
}

/// The clock's answer to the root's read: check the stashed claim, then clear the stash.
fn clock_reply(input: &ReceiveInput) -> Response {
    let Reply::Timestamp(ts) = Reply::from_message(&input.message) else { panic!("clock: not a timestamp") };
    let stash: [u8; 8] = input.pre_state.as_ref().try_into().expect("clock: no claim stashed");
    check_clock(ts, u64::from_le_bytes(stash)).unwrap_or_else(|e| panic!("clock: {e}"));
    Response::set_state(Vec::new())
}

/// The messages of one root call.
struct Ctx<'a> {
    input: &'a ReceiveInput,
    sends: Vec<SyncMessage>,
}

impl<'a> Ctx<'a> {
    /// The signer: the receiver of the root message, which the transaction must sign for.
    fn signer(&self) -> AccountId {
        assert!(self.input.is_authorized(), "plan: the transaction does not sign for the receiver");
        self.input.receiver.account_id
    }

    /// Send `effect` to the PDA of `seed`, granted by the seed.
    fn send(&mut self, seed: [u8; 32], effect: &Effect) {
        let (program, seed) = (self.input.receiver.program_account_id, PdaSeed::new(seed));
        let to = LezActor::new(AccountId::for_public_pda(&program, &seed), program);
        self.sends.push(SyncMessage::new(to, effect).with_pda_seeds([seed]));
    }

    fn community(&mut self, community_id: &[u8; 32], effect: &Effect) {
        self.send(seed::community(community_id), effect);
    }

    fn member(&mut self, community_id: &[u8; 32], user: &[u8; 32], effect: &Effect) {
        self.send(seed::member(community_id, user), effect);
    }

    /// The start of every role instruction: the guard on the signer's `Member`.
    fn open(&mut self, auth: &Auth) -> Actor {
        let actor = Actor { account: self.signer().into_value(), claimed: auth.claimed };
        self.member(&auth.community_id, &actor.account, &Effect::Signer { community_id: auth.community_id, actor, now_ms: auth.now_ms });
        actor
    }

    /// Stash `now_ms`, read the clock (its reply runs before the effects), then send the effects.
    fn finish(self, now_ms: u64) -> Response {
        let read = SyncMessage::new(clock_actor(), &Clock::ReadTimestamp { granularity: 1 });
        self.send_all(Response::set_state(now_ms.to_le_bytes().to_vec()).send(read))
    }

    fn send_all(self, r: Response) -> Response {
        self.sends.into_iter().fold(r, Response::send)
    }
}

fn nonempty<T>(items: &[T]) {
    assert!(!items.is_empty(), "plan: {}", RuleError::EmptyBatch);
}

fn root(input: &ReceiveInput, instruction: Instruction) -> Response {
    #[cfg(not(feature = "probe"))]
    assert!(!matches!(instruction, Instruction::Reserved(_)), "plan: instruction 1 is reserved: the probe is not in this build");
    let mut c = Ctx { input, sends: vec![] };
    let now_ms = match instruction {
        #[cfg(feature = "probe")]
        Instruction::Probe(p) => return probe(c, p),
        #[cfg(not(feature = "probe"))]
        Instruction::Reserved(_) => unreachable!("refused above"),
        Instruction::Anchor(AnchorIx { record, now_ms }) => {
            check_anchor(&record).unwrap_or_else(|e| panic!("anchor: {e}"));
            let signer = c.signer().into_value();
            c.member(&record.community_id, &signer, &Effect::AnchorSigner { record: record.clone(), signer, now_ms });
            c.send(checkpoint_seed(&record.community_id, &record.heads_root), &Effect::Anchor(record));
            now_ms
        }
        Instruction::CreateCommunity(CreateCommunityIx { args, now_ms }) => {
            assert_eq!(c.signer().into_value(), args.creator, "create_community: the creator must sign");
            let (community_id, creator) = (args.community_id, args.creator);
            c.community(&community_id, &Effect::CreateCommunity { args: args.clone(), now_ms });
            c.member(&community_id, &creator, &Effect::CreateMember { args, now_ms });
            now_ms
        }
        Instruction::SetDetails(ix) => set_pointer(&mut c, Pointer::Details, ix),
        Instruction::SetPlaces(ix) => set_pointer(&mut c, Pointer::Places, ix),
        Instruction::SetKeyring(ix) => set_pointer(&mut c, Pointer::Keyring, ix),
        Instruction::ApproveBatch(ix) => {
            nonempty(&ix.items);
            let Auth { community_id, now_ms, .. } = ix.auth;
            let actor = c.open(&ix.auth);
            let new_members = ix.items.iter().filter(|e| e.is_new).count();
            c.community(
                &community_id,
                &Effect::ApproveCommunity {
                    community_id,
                    actor,
                    roster_len: ix.roster_len,
                    new_members: u32::try_from(new_members).expect("batch fits u32"),
                    keyring_cid: ix.keyring_cid,
                    keyring_sha256: ix.keyring_sha256,
                    now_ms,
                },
            );
            for e in ix.items {
                let body = JoinBody::parse(e.item.request[..JOIN_BODY_LEN].try_into().expect("162 bytes"))
                    .unwrap_or_else(|| panic!("approve: {}", RuleError::BadJoinRequest));
                c.member(
                    &community_id,
                    &body.user_account,
                    &Effect::Approve { community_id, actor, item: e.item, is_new: e.is_new, now_ms },
                );
            }
            now_ms
        }
        Instruction::SetRoleBatch(ix) => {
            nonempty(&ix.items);
            let Auth { community_id, now_ms, .. } = ix.auth;
            let actor = c.open(&ix.auth);
            let not_super = ix.items.iter().map(|i| i.user).collect();
            c.community(&community_id, &Effect::CommunityGuard { community_id, actor, not_super });
            for i in ix.items {
                c.member(&community_id, &i.user, &Effect::SetRole { actor, role: i.role, now_ms });
            }
            now_ms
        }
        Instruction::RevokeBatch(ix) => {
            nonempty(&ix.items);
            let Auth { community_id, now_ms, .. } = ix.auth;
            let actor = c.open(&ix.auth);
            let targets = ix.items.iter().map(|i| i.user).collect();
            c.community(
                &community_id,
                &Effect::RevokeCommunity {
                    community_id,
                    actor,
                    targets,
                    keyring_cid: ix.keyring_cid,
                    keyring_sha256: ix.keyring_sha256,
                    now_ms,
                },
            );
            for i in ix.items {
                c.member(&community_id, &i.user, &Effect::Revoke { actor, reason_sha256: i.reason_sha256, now_ms });
            }
            now_ms
        }
        Instruction::SetProfileBatch(ix) => {
            nonempty(&ix.items);
            let Auth { community_id, now_ms, .. } = ix.auth;
            let actor = c.open(&ix.auth);
            c.community(&community_id, &Effect::CommunityGuard { community_id, actor, not_super: vec![] });
            for i in ix.items {
                c.member(&community_id, &i.user, &Effect::SetProfile { actor, cid: i.cid, sha256: i.sha256, version: i.version, now_ms });
            }
            now_ms
        }
        Instruction::SetBackup(SetBackupIx { community_id, now_ms, cid, sha256 }) => {
            let signer = c.signer().into_value();
            c.member(&community_id, &signer, &Effect::BackupSigner { community_id, signer, now_ms });
            c.send(seed::backup(&community_id, &signer), &Effect::SetBackup { community_id, user: signer, cid, sha256, now_ms });
            now_ms
        }
        Instruction::SuperAdminAdd(ix) => {
            super_admin(&mut c, &ix, |community_id, actor, target, now_ms| Effect::SuperAdd { community_id, actor, target, now_ms }, true)
        }
        Instruction::SuperAdminRemove(ix) => super_admin(
            &mut c,
            &ix,
            |community_id, actor, target, now_ms| Effect::SuperRemove { community_id, actor, target, now_ms },
            false,
        ),
        Instruction::SuperAdminTransfer(ix) => super_admin(
            &mut c,
            &ix,
            |community_id, actor, target, now_ms| Effect::SuperTransfer { community_id, actor, target, now_ms },
            true,
        ),
    };
    c.finish(now_ms)
}

fn set_pointer(c: &mut Ctx, kind: Pointer, ix: SetPointerIx) -> u64 {
    let Auth { community_id, now_ms, .. } = ix.auth;
    let actor = c.open(&ix.auth);
    c.community(&community_id, &Effect::SetPointer { kind, community_id, actor, cid: ix.cid, sha256: ix.sha256, now_ms });
    now_ms
}

/// The three super admin instructions: the `Community` op, then, for add and transfer, the target's `Promote`.
fn super_admin(c: &mut Ctx, ix: &SuperAdminIx, op: fn([u8; 32], Actor, [u8; 32], u64) -> Effect, promote: bool) -> u64 {
    let Auth { community_id, now_ms, .. } = ix.auth;
    let actor = c.open(&ix.auth);
    c.community(&community_id, &op(community_id, actor, ix.target, now_ms));
    if promote {
        c.member(&community_id, &ix.target, &Effect::Promote { actor, now_ms });
    }
    now_ms
}

/// The P0 probe. The balance step needs a read of another program's state, which LEZ v0.4 only
/// offers by message: it is not ported.
#[cfg(feature = "probe")]
fn probe(mut c: Ctx, p: Probe) -> Response {
    c.signer();
    check_probe(&p).unwrap_or_else(|e| panic!("probe: {e}"));
    assert_eq!(p.flags & PROBE_BALANCE, 0, "probe: the balance step is not ported to LEZ v0.4");
    if p.flags & PROBE_MEMBERS != 0 {
        for i in 0..p.n_members {
            c.send(member_seed(&p.salt, i), &Effect::Member(member_record(&p.salt, i)));
        }
    }
    if p.flags & PROBE_CLOCK != 0 { c.finish(p.now_ms) } else { c.send_all(Response::keep_state()) }
}
