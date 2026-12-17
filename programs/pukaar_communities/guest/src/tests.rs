//! The handler as a plain function. `Chain` plays the LEZ v0.4 executor of a public transaction: it
//! delivers the root message, then every sync message depth-first in send order, answers the clock's
//! reads, refuses an actor that the transaction did not declare, grants a PDA actor the seed its sender
//! names, and keeps the new states only if no delivery panicked.

use super::*;
use lee_core::{
    account::ActorState,
    signing_key::{KeyType, SigningKeyState},
};
use std::collections::{BTreeSet, HashMap};
use std::panic::{AssertUnwindSafe, catch_unwind};

const PROGRAM: AccountId = AccountId::new([0x77; 32]);
const NOW: u64 = 1_000_000;
// People, as in the rules tests.
const A: u8 = 1; // creator, super admin
const D: u8 = 2; // deputy admin
const S: u8 = 3; // steward
const R1: u8 = 4;
const R2: u8 = 5;
const OUT: u8 = 9; // not a member

fn user(n: u8) -> AccountId {
    AccountId::new(lez_account_id(&[n; 32]))
}

fn h(n: u8) -> [u8; 32] {
    [n; 32]
}

fn community_id() -> [u8; 32] {
    seed::community_id(&user(A).into_value(), &h(9))
}

fn derive(seed: [u8; 32]) -> AccountId {
    AccountId::for_public_pda(&PROGRAM, &PdaSeed::new(seed))
}

fn community_acct() -> AccountId {
    derive(seed::community(&community_id()))
}

fn member_acct(n: u8) -> AccountId {
    derive(seed::member(&community_id(), &user(n).into_value()))
}

fn prog(id: AccountId) -> LezActor {
    LezActor::new(id, PROGRAM)
}

/// Community, signer Member, then the targets' Members (the signer's own is not repeated).
fn role_accounts(signer: u8, targets: &[u8]) -> Vec<AccountId> {
    let mut v = vec![community_acct(), member_acct(signer)];
    for t in targets {
        if !v.contains(&member_acct(*t)) {
            v.push(member_acct(*t));
        }
    }
    v
}

fn auth(claimed: Rank) -> Auth {
    Auth { community_id: community_id(), now_ms: NOW, claimed }
}

fn create_args() -> CreateCommunity {
    CreateCommunity {
        creator: user(A).into_value(),
        salt: h(9),
        community_id: community_id(),
        pukaar_key: h(0xA1),
        details_cid: "details1".into(),
        details_sha256: h(11),
        places_cid: "places1".into(),
        places_sha256: h(12),
        keyring_cid: "keyring1".into(),
        keyring_sha256: h(13),
        gates: GateConfig::default(),
        access_duration_ms: 0,
        renew_window_ms: 0,
    }
}

fn entry(n: u8, role: Role, nonce: u64, is_new: bool) -> ApproveEntry {
    let body = JoinBody {
        community_id: community_id(),
        user_account: user(n).into_value(),
        user_schnorr_pk: [n; 32],
        pukaar_ed_pk: [n + 100; 32],
        nonce,
        valid_until_ms: NOW + 1000,
    };
    let request = [&body.encode()[..], &[0xEE; 128]].concat().try_into().unwrap();
    ApproveEntry {
        item: ApproveItem { request, role, profile_cid: format!("profile{n}"), profile_sha256: h(n), profile_version: 1 },
        is_new,
    }
}

fn panic_text(e: Box<dyn std::any::Any + Send>) -> String {
    e.downcast_ref::<String>().cloned().or_else(|| e.downcast_ref::<&str>().map(|s| (*s).into())).unwrap_or_default()
}

struct Chain {
    states: HashMap<LezActor, Vec<u8>>,
    clock_ms: u64,
}

impl Chain {
    fn new() -> Self {
        Self { states: HashMap::new(), clock_ms: NOW }
    }

    /// A chain with the community created by A.
    fn with_community() -> Self {
        let mut c = Self::new();
        let ix = Instruction::CreateCommunity(CreateCommunityIx { args: create_args(), now_ms: NOW });
        c.send(A, vec![community_acct(), member_acct(A)], ix).unwrap();
        c
    }

    /// The community with D (admin), S (steward), R1 and R2 (residents), approved by A.
    fn full() -> Self {
        let mut c = Self::with_community();
        let items = vec![
            entry(D, Role::Admin, 1, true),
            entry(S, Role::Steward, 1, true),
            entry(R1, Role::Resident, 1, true),
            entry(R2, Role::Resident, 1, true),
        ];
        c.approve(A, Rank::SuperAdmin, 1, items).unwrap();
        c
    }

    /// One transaction that `signer` signs. It declares the root, the clock and `declared` (actors of this program).
    fn send(&mut self, signer: u8, declared: Vec<AccountId>, ix: Instruction) -> Result<(), String> {
        let root = prog(user(signer));
        self.deliver(root, BTreeSet::from([root]), declared, &ix)
    }

    fn deliver(&mut self, root: LezActor, grants: BTreeSet<LezActor>, declared: Vec<AccountId>, ix: &Instruction) -> Result<(), String> {
        let declared: BTreeSet<LezActor> = declared.into_iter().map(prog).chain([root, clock_actor()]).collect();
        let (mut next, clock_ms) = (self.states.clone(), self.clock_ms);
        catch_unwind(AssertUnwindSafe(|| {
            let mut stack = vec![(None, SyncMessage { to: root, message: borsh::to_vec(ix).unwrap(), pda_seeds: BTreeSet::new(), grants })];
            while let Some((from, SyncMessage { to, message, pda_seeds, mut grants })) = stack.pop() {
                assert!(declared.contains(&to), "undeclared actor");
                let issuer = from.map(|f: LezActor| f.program_account_id);
                if issuer.is_some_and(|p| pda_seeds.iter().any(|s| AccountId::for_public_pda(&p, s) == to.account_id)) {
                    grants.insert(to);
                }
                let sent = if to == clock_actor() {
                    let Clock::ReadTimestamp { granularity } = borsh::from_slice(&message).unwrap() else { panic!("not a read") };
                    vec![SyncMessage::new(
                        from.expect("the clock replies to its sender"),
                        &Reply::Timestamp(clock_ms - clock_ms % granularity),
                    )]
                } else {
                    let pre_state = ActorState::from(next.get(&to).cloned().unwrap_or_default());
                    let input = ReceiveInput { receiver: to, from, grants, pre_state, message };
                    let r = handle(&input);
                    match r.post_state.map(ActorState::into_inner) {
                        Some(s) if s.is_empty() => drop(next.remove(&to)),
                        Some(s) => drop(next.insert(to, s)),
                        None => {}
                    }
                    assert!(r.sync_messages.iter().all(|m| m.grants.is_subset(&input.grants)), "unheld grant");
                    r.sync_messages
                };
                stack.extend(sent.into_iter().rev().map(|m| (Some(to), m)));
            }
        }))
        .map_err(panic_text)?;
        self.states = next;
        Ok(())
    }

    fn approve(&mut self, signer: u8, claimed: Rank, roster_len: u32, items: Vec<ApproveEntry>) -> Result<(), String> {
        let mut accounts = role_accounts(signer, &[]);
        accounts.extend(items.iter().map(|e| {
            let body = JoinBody::parse(e.item.request[..JOIN_BODY_LEN].try_into().unwrap()).unwrap();
            derive(seed::member(&community_id(), &body.user_account))
        }));
        let ix = Instruction::ApproveBatch(ApproveBatchIx {
            auth: auth(claimed),
            roster_len,
            keyring_cid: "keyring2".into(),
            keyring_sha256: h(23),
            items,
        });
        self.send(signer, accounts, ix)
    }

    fn state(&self, id: AccountId) -> &[u8] {
        &self.states[&prog(id)]
    }

    fn community(&self) -> Community {
        Community::decode(self.state(community_acct())).unwrap()
    }

    fn member(&self, n: u8) -> Member {
        Member::decode(self.state(member_acct(n))).unwrap()
    }

    fn snapshot(&self) -> HashMap<LezActor, Vec<u8>> {
        self.states.clone()
    }
}

/// The call fails and the states are as before.
fn fails(c: &mut Chain, signer: u8, accounts: Vec<AccountId>, ix: Instruction, why: &str) {
    let before = c.snapshot();
    let err = c.send(signer, accounts, ix).expect_err("the call must fail");
    assert!(err.contains(why), "wanted {why:?}, got {err:?}");
    assert_eq!(c.states, before, "a failed call leaves the state as it was");
}

#[test]
fn instruction_indices_are_stable() {
    let b = |ix: &Instruction| borsh::to_vec(ix).unwrap()[0];
    let rec = CheckpointRecord { community_id: h(1), heads_root: h(2), n_events: 0, signer_pk: h(0), sig_r: h(0), sig_s: h(0) };
    assert_eq!(b(&Instruction::Anchor(AnchorIx { record: rec, now_ms: 0 })), 0);
    assert_eq!(b(&Instruction::CreateCommunity(CreateCommunityIx { args: create_args(), now_ms: 0 })), 2);
    let sa = SuperAdminIx { auth: auth(Rank::SuperAdmin), target: h(1) };
    assert_eq!(b(&Instruction::SuperAdminAdd(sa.clone())), 10);
    assert_eq!(b(&Instruction::SuperAdminTransfer(sa)), 12);
    assert_eq!(b(&Instruction::SetBackup(SetBackupIx { community_id: community_id(), now_ms: 0, cid: "c".into(), sha256: h(1) })), 13);
}

#[test]
fn account_id_matches_lee_core() {
    for pk in [[7; 32], h(0xC6)] {
        let key = SigningKeyState { key_type: KeyType::Schnorr, key_commitment: lez_key_commitment(&pk) };
        assert_eq!(AccountId::for_initial_key(&key), Some(AccountId::new(lez_account_id(&pk))));
    }
}

#[test]
fn create_community_writes_community_and_creator() {
    let c = Chain::with_community();
    let (s, m) = (c.community(), c.member(A));
    assert_eq!(
        (s.community_id, s.super_admins[0], s.roster_len, s.key_epoch, s.created_at_ms),
        (community_id(), Some(user(A).into_value()), 1, 1, NOW)
    );
    assert_eq!((m.role, m.user, m.status), (Role::Admin, user(A).into_value(), MemberStatus::Active));
    // the clock reply cleared the stash: only the two records are written
    assert_eq!(c.states.len(), 2);
}

#[test]
fn create_community_negatives() {
    let mut c = Chain::with_community();
    let ix = Instruction::CreateCommunity(CreateCommunityIx { args: create_args(), now_ms: NOW });
    let accts = vec![community_acct(), member_acct(A)];
    fails(&mut c, A, accts.clone(), ix.clone(), "already written");
    // somebody else signs for the creator
    fails(&mut Chain::new(), D, accts.clone(), ix.clone(), "the creator must sign");
    // the transaction does not declare the Community PDA
    fails(&mut Chain::new(), A, vec![derive(h(5)), member_acct(A)], ix.clone(), "undeclared actor");
    // a claimed community_id that is not sha256(creator, salt)
    let mut args = create_args();
    args.community_id = h(7);
    let bad = Instruction::CreateCommunity(CreateCommunityIx { args, now_ms: NOW });
    let accts7 = vec![derive(seed::community(&h(7))), derive(seed::member(&h(7), &user(A).into_value()))];
    fails(&mut Chain::new(), A, accts7, bad, "community_id is not");
    // gates must be off and the access duration 0 in P1
    let mut args = create_args();
    args.access_duration_ms = 5;
    fails(
        &mut Chain::new(),
        A,
        accts.clone(),
        Instruction::CreateCommunity(CreateCommunityIx { args, now_ms: NOW }),
        "access_duration_ms stays 0",
    );
    let mut args = create_args();
    args.gates.native_min = Some(1);
    fails(&mut Chain::new(), A, accts, Instruction::CreateCommunity(CreateCommunityIx { args, now_ms: NOW }), "gates stay off");
}

#[test]
fn approve_batch_writes_members_and_community() {
    let c = Chain::full();
    let s = c.community();
    assert_eq!((s.roster_len, s.keyring_cid.as_str(), s.keyring_sha256, s.key_epoch), (5, "keyring2", h(23), 1));
    let m = c.member(S);
    assert_eq!(
        (m.role, m.granted_by, m.profile_cid.as_str(), m.profile_version, m.last_req_nonce),
        (Role::Steward, user(A).into_value(), "profile3", 1, 1)
    );
    assert_eq!(c.member(D).role, Role::Admin);
}

#[test]
fn approve_batch_negatives() {
    let mut c = Chain::with_community();
    let ok = |n, role| entry(n, role, 1, true);
    // a stale roster_len
    assert!(c.approve(A, Rank::SuperAdmin, 7, vec![ok(D, Role::Admin)]).unwrap_err().contains("roster_len changed"));
    // a good first item and a bad second one: nothing is written
    let before = c.snapshot();
    let err = c.approve(A, Rank::SuperAdmin, 1, vec![ok(S, Role::Steward), entry(R1, Role::Resident, 1, false)]).unwrap_err();
    assert!(err.contains("the claimed role is not the stored one"), "{err}");
    assert_eq!(c.states, before);
    // a lie about the rank: A is the super admin, so claiming plain Admin is refused by the Community
    assert!(c.approve(A, Rank::Admin, 1, vec![ok(R1, Role::Resident)]).unwrap_err().contains("claimed role"));
    assert_eq!(c.states, before);
    // a member who claims to be an admin
    let mut c = Chain::full();
    let before = c.snapshot();
    assert!(c.approve(S, Rank::Admin, 5, vec![ok(OUT, Role::Resident)]).unwrap_err().contains("claimed role"));
    // a steward who tells the truth cannot approve
    assert!(c.approve(S, Rank::Steward, 5, vec![ok(OUT, Role::Resident)]).unwrap_err().contains("does not allow"));
    // a resident cannot either
    assert!(c.approve(R1, Rank::Resident, 5, vec![ok(OUT, Role::Resident)]).unwrap_err().contains("does not allow"));
    // a plain admin cannot give the admin role
    assert!(c.approve(D, Rank::Admin, 5, vec![ok(OUT, Role::Admin)]).unwrap_err().contains("does not allow"));
    // someone who is not a member signs
    assert!(c.approve(OUT, Rank::Admin, 5, vec![ok(OUT + 1, Role::Resident)]).unwrap_err().contains("no record"));
    // an active member again
    assert!(c.approve(A, Rank::SuperAdmin, 5, vec![entry(S, Role::Steward, 2, false)]).unwrap_err().contains("already an active member"));
    // a client that says "new" for an existing member
    assert!(c.approve(A, Rank::SuperAdmin, 5, vec![entry(S, Role::Steward, 2, true)]).unwrap_err().contains("claimed role"));
    assert_eq!(c.states, before);
    // an empty batch
    assert!(c.approve(A, Rank::SuperAdmin, 5, vec![]).unwrap_err().contains("no item"));
}

#[test]
fn a_wrong_member_pda_is_refused() {
    let mut c = Chain::with_community();
    let mut accts = role_accounts(A, &[]);
    accts.push(derive(h(1))); // not the PDA of D
    let ix = Instruction::ApproveBatch(ApproveBatchIx {
        auth: auth(Rank::SuperAdmin),
        roster_len: 1,
        keyring_cid: "k2".into(),
        keyring_sha256: h(1),
        items: vec![entry(D, Role::Admin, 1, true)],
    });
    fails(&mut c, A, accts, ix, "undeclared actor");
}

#[test]
fn set_role_batch() {
    let mut c = Chain::full();
    let call = |claimed, items: Vec<(u8, Role)>| {
        (
            role_accounts(D, &items.iter().map(|i| i.0).collect::<Vec<_>>()),
            Instruction::SetRoleBatch(SetRoleBatchIx {
                auth: auth(claimed),
                items: items.iter().map(|(n, r)| RoleItem { user: user(*n).into_value(), role: *r }).collect(),
            }),
        )
    };
    let (a, ix) = call(Rank::Admin, vec![(S, Role::Resident), (R1, Role::Steward)]);
    c.send(D, a, ix).unwrap();
    assert_eq!((c.member(S).role, c.member(R1).role, c.member(S).granted_by), (Role::Resident, Role::Steward, user(D).into_value()));
    // an admin cannot give the admin role, and cannot touch an admin or the super admin
    for (n, r) in [(R2, Role::Admin), (A, Role::Resident)] {
        let (a, ix) = call(Rank::Admin, vec![(n, r)]);
        fails(&mut c, D, a, ix, if n == A { "cannot be revoked or have the role changed" } else { "does not allow" });
    }
    // the super admin changes an admin
    let ix = Instruction::SetRoleBatch(SetRoleBatchIx {
        auth: auth(Rank::SuperAdmin),
        items: vec![RoleItem { user: user(D).into_value(), role: Role::Steward }],
    });
    c.send(A, role_accounts(A, &[D]), ix).unwrap();
    assert_eq!(c.member(D).role, Role::Steward);
    // the batch is atomic: the second item fails, the first is not written
    let ix = Instruction::SetRoleBatch(SetRoleBatchIx {
        auth: auth(Rank::SuperAdmin),
        items: vec![
            RoleItem { user: user(R2).into_value(), role: Role::Steward },
            RoleItem { user: user(A).into_value(), role: Role::Resident },
        ],
    });
    fails(&mut c, A, role_accounts(A, &[R2]), ix, "cannot be revoked or have the role changed");
    assert_eq!(c.member(R2).role, Role::Resident);
}

fn revoke(claimed: Rank, signer: u8, items: &[(u8, u8)]) -> (Vec<AccountId>, Instruction) {
    (
        role_accounts(signer, &items.iter().map(|i| i.0).collect::<Vec<_>>()),
        Instruction::RevokeBatch(RevokeBatchIx {
            auth: auth(claimed),
            keyring_cid: "keyring3".into(),
            keyring_sha256: h(33),
            items: items.iter().map(|(n, why)| RevokeItem { user: user(*n).into_value(), reason_sha256: h(*why) }).collect(),
        }),
    )
}

#[test]
fn revoke_batch_rotates_the_key() {
    let mut c = Chain::full();
    // the super admin is never revoked, not even by themselves; an admin cannot revoke an admin
    let (a, ix) = revoke(Rank::Admin, D, &[(A, 1)]);
    fails(&mut c, D, a, ix, "cannot be revoked");
    let (a, ix) = revoke(Rank::SuperAdmin, A, &[(A, 1)]);
    fails(&mut c, A, a, ix, "cannot be revoked");
    // an empty reason
    let (a, ix) = revoke(Rank::Admin, D, &[(R1, 0)]);
    fails(&mut c, D, a, ix, "needs a reason");
    // a steward cannot revoke
    let (a, ix) = revoke(Rank::Steward, S, &[(R1, 1)]);
    fails(&mut c, S, a, ix, "does not allow");
    // the happy path
    let (a, ix) = revoke(Rank::Admin, D, &[(R1, 1), (R2, 2)]);
    c.send(D, a, ix).unwrap();
    let (s, m) = (c.community(), c.member(R2));
    assert_eq!((s.key_epoch, s.keyring_cid.as_str(), s.keyring_sha256, s.roster_len), (2, "keyring3", h(33), 5));
    assert_eq!((m.status, m.revoked.unwrap().reason_sha256), (MemberStatus::Removed, h(2)));
    // a removed member can no longer sign
    let (a, ix) = revoke(Rank::Resident, R1, &[(R2, 1)]);
    fails(&mut c, R1, a, ix, "not active");
}

#[test]
fn set_profile_batch() {
    let mut c = Chain::full();
    let item = |n: u8, version| ProfileItem { user: user(n).into_value(), cid: format!("newprofile{n}"), sha256: h(50 + n), version };
    let call = |claimed, signer, items: Vec<ProfileItem>| {
        let targets: Vec<u8> = (0..=9).filter(|n| items.iter().any(|i| i.user == user(*n).into_value())).collect();
        (role_accounts(signer, &targets), Instruction::SetProfileBatch(SetProfileBatchIx { auth: auth(claimed), items }))
    };
    // the signer's own profile is in the same batch: its Member actor is declared once
    let (a, ix) = call(Rank::Admin, D, vec![item(R1, 2), item(D, 2)]);
    c.send(D, a, ix).unwrap();
    assert_eq!((c.member(R1).profile_cid.as_str(), c.member(R1).profile_version, c.member(D).profile_version), ("newprofile4", 2, 2));
    // the version does not grow
    let (a, ix) = call(Rank::Admin, D, vec![item(R2, 2), item(R1, 2)]);
    fails(&mut c, D, a, ix, "does not grow");
    let (a, ix) = call(Rank::Admin, D, vec![item(R1, 1)]);
    fails(&mut c, D, a, ix, "does not grow");
    // only an admin
    let (a, ix) = call(Rank::Steward, S, vec![item(R1, 3)]);
    fails(&mut c, S, a, ix, "does not allow");
}

#[test]
fn set_details_places_keyring() {
    let mut c = Chain::full();
    let ix = |k: fn(SetPointerIx) -> Instruction, claimed| k(SetPointerIx { auth: auth(claimed), cid: "newcid".into(), sha256: h(60) });
    c.send(D, role_accounts(D, &[]), ix(Instruction::SetDetails, Rank::Admin)).unwrap();
    c.send(D, role_accounts(D, &[]), ix(Instruction::SetPlaces, Rank::Admin)).unwrap();
    c.send(A, role_accounts(A, &[]), ix(Instruction::SetKeyring, Rank::SuperAdmin)).unwrap();
    let s = c.community();
    assert_eq!((s.details_cid.as_str(), s.places_cid.as_str(), s.keyring_cid.as_str(), s.key_epoch), ("newcid", "newcid", "newcid", 1));
    fails(&mut c, S, role_accounts(S, &[]), ix(Instruction::SetDetails, Rank::Steward), "does not allow");
    let mut bad = ix(Instruction::SetDetails, Rank::Admin);
    if let Instruction::SetDetails(p) = &mut bad {
        p.cid = "not a cid!".into();
    }
    fails(&mut c, D, role_accounts(D, &[]), bad, "CID");
}

#[test]
fn super_admin_add_remove_transfer() {
    let mut c = Chain::full();
    let sa = |claimed, target| SuperAdminIx { auth: auth(claimed), target: user(target).into_value() };
    // only a super admin
    fails(&mut c, D, role_accounts(D, &[S]), Instruction::SuperAdminAdd(sa(Rank::Admin, S)), "does not allow");
    // add R1, and then no third
    c.send(A, role_accounts(A, &[R1]), Instruction::SuperAdminAdd(sa(Rank::SuperAdmin, R1))).unwrap();
    assert_eq!((c.community().super_admins[1], c.member(R1).role), (Some(user(R1).into_value()), Role::Admin));
    fails(&mut c, A, role_accounts(A, &[S]), Instruction::SuperAdminAdd(sa(Rank::SuperAdmin, S)), "already two");
    // never remove self; remove the other one
    fails(&mut c, A, role_accounts(A, &[]), Instruction::SuperAdminRemove(sa(Rank::SuperAdmin, A)), "never removes");
    c.send(A, role_accounts(A, &[]), Instruction::SuperAdminRemove(sa(Rank::SuperAdmin, R1))).unwrap();
    assert_eq!(c.community().super_admins, [Some(user(A).into_value()), None]);
    // transfer: D takes the slot, A stays an admin
    c.send(A, role_accounts(A, &[D]), Instruction::SuperAdminTransfer(sa(Rank::SuperAdmin, D))).unwrap();
    assert_eq!(c.community().super_admins, [Some(user(D).into_value()), None]);
    assert_eq!(c.member(A).role, Role::Admin);
    // A now claims super admin and is refused
    fails(&mut c, A, role_accounts(A, &[S]), Instruction::SuperAdminAdd(sa(Rank::SuperAdmin, S)), "claimed role");
}

#[test]
fn a_stale_or_future_clock_claim_fails() {
    let mut c = Chain::full();
    let ix = |now_ms| {
        Instruction::SetDetails(SetPointerIx {
            auth: Auth { community_id: community_id(), now_ms, claimed: Rank::Admin },
            cid: "c".into(),
            sha256: h(1),
        })
    };
    c.clock_ms = NOW + 2_000_000;
    c.send(D, role_accounts(D, &[]), ix(NOW + 2_000_000 - CLOCK_TOLERANCE_MS)).unwrap();
    fails(&mut c, D, role_accounts(D, &[]), ix(NOW + 2_000_000 - CLOCK_TOLERANCE_MS - 1), "too far behind");
    fails(&mut c, D, role_accounts(D, &[]), ix(NOW + 2_000_001), "ahead of the clock");
    c.clock_ms = 0;
    fails(&mut c, D, role_accounts(D, &[]), ix(0), "not written yet");
}

#[test]
fn anchor_needs_an_active_member() {
    let mut c = Chain::full();
    let (pk1, pk2) = (c.member(R1).pukaar_key, c.member(R2).pukaar_key);
    let rec =
        |signer_pk| CheckpointRecord { community_id: community_id(), heads_root: h(8), n_events: 3, signer_pk, sig_r: h(0), sig_s: h(0) };
    let cp = derive(checkpoint_seed(&community_id(), &h(8)));
    let ix = |pk| Instruction::Anchor(AnchorIx { record: rec(pk), now_ms: NOW });
    let accts = |n| vec![member_acct(n), cp];
    let (ix_r1, ix_r2, junk) = (ix(pk1), ix(pk2), ix(h(0)));
    // the member state does not exist for a stranger
    fails(&mut c, OUT, accts(OUT), ix_r1.clone(), "no record");
    // a record that carries a key other than the key of the signer
    fails(&mut c, R1, accts(R1), junk, "signer_pk");
    c.send(R1, accts(R1), ix_r1).unwrap();
    assert_eq!(CheckpointRecord::decode(c.state(cp)), Some(rec(pk1)));
    // the same (community, root) twice
    fails(&mut c, R2, accts(R2), ix_r2, "already anchored");
    // a removed member
    let (a, revoke_r2) = revoke(Rank::Admin, D, &[(R2, 1)]);
    c.send(D, a, revoke_r2).unwrap();
    let other = Instruction::Anchor(AnchorIx { record: CheckpointRecord { heads_root: h(9), ..rec(pk1) }, now_ms: NOW });
    let cp2 = derive(checkpoint_seed(&community_id(), &h(9)));
    fails(&mut c, R2, vec![member_acct(R2), cp2], other, "not active");
}

fn backup_acct(n: u8) -> AccountId {
    derive(seed::backup(&community_id(), &user(n).into_value()))
}

/// Signer Member, backup pointer of `pointer`.
fn backup_call(signer: u8, pointer: u8, cid: &str, sha: u8) -> (Vec<AccountId>, Instruction) {
    let accounts = vec![member_acct(signer), backup_acct(pointer)];
    (accounts, Instruction::SetBackup(SetBackupIx { community_id: community_id(), now_ms: NOW, cid: cid.into(), sha256: h(sha) }))
}

#[test]
fn a_backup_overwrites_the_same_record_of_the_member() {
    let mut c = Chain::full();
    let rec = |c: &Chain, n: u8| BackupPointer::decode(c.state(backup_acct(n))).unwrap();
    let (a, ix) = backup_call(R1, R1, "cidone", 1);
    c.send(R1, a, ix).unwrap();
    assert_eq!((rec(&c, R1).cid.as_str(), rec(&c, R1).rev, rec(&c, R1).user), ("cidone", 1, user(R1).into_value()));
    // the second backup: same address, new CID, the count grows
    let (a, ix) = backup_call(R1, R1, "cidtwo", 2);
    c.send(R1, a, ix).unwrap();
    assert_eq!((rec(&c, R1).cid.as_str(), rec(&c, R1).sha256, rec(&c, R1).rev), ("cidtwo", h(2), 2));
    // one record for each (community, user): R2 starts its own, R1 is untouched
    let (a, ix) = backup_call(R2, R2, "cidthree", 3);
    c.send(R2, a, ix).unwrap();
    assert_eq!((rec(&c, R1).cid.as_str(), rec(&c, R2).cid.as_str()), ("cidtwo", "cidthree"));
}

#[test]
fn a_backup_has_negatives() {
    let mut c = Chain::full();
    // the pointer of another member is not the signer's: the program sends to the signer's own
    let (a, ix) = backup_call(R1, R2, "cidone", 1);
    fails(&mut c, R1, a, ix, "undeclared actor");
    // a stranger has no Member record
    let (a, ix) = backup_call(OUT, OUT, "cidone", 1);
    fails(&mut c, OUT, a, ix, "no record");
    // a CID is letters and digits
    let (a, ix) = backup_call(R1, R1, "bad cid!", 1);
    fails(&mut c, R1, a, ix, "CID");
    // a removed member
    let (a, revoke_r2) = revoke(Rank::Admin, D, &[(R2, 1)]);
    c.send(D, a, revoke_r2).unwrap();
    let (a, ix) = backup_call(R2, R2, "cidone", 1);
    fails(&mut c, R2, a, ix, "not active");
    // a claim far ahead of the clock
    let (a, mut ix) = backup_call(R1, R1, "cidone", 1);
    if let Instruction::SetBackup(b) = &mut ix {
        b.now_ms = NOW + 10 * 60 * 1000;
    }
    fails(&mut c, R1, a, ix, "ahead of the clock");
}

#[cfg(feature = "probe")]
#[test]
fn the_probe_still_runs() {
    let salt = h(1);
    let mut c = Chain::new();
    c.send(A, vec![], Instruction::Probe(sample_probe(PROBE_CLOCK, NOW, 0, 0, salt))).unwrap();
    let members = (0..2).map(|i| derive(member_seed(&salt, i))).collect();
    c.send(A, members, Instruction::Probe(sample_probe(PROBE_MEMBERS, 0, 0, 2, salt))).unwrap();
    assert_eq!(c.state(derive(member_seed(&salt, 1))), member_record(&salt, 1));
}

// ---- security review ----

/// F3: a signer's grant can reach a chained call of the same transaction, so the program refuses
/// every call that another program makes.
#[test]
fn a_call_from_another_program_is_refused() {
    let ix = Instruction::SetDetails(SetPointerIx { auth: auth(Rank::Admin), cid: "c".into(), sha256: h(1) });
    let root = prog(user(D));
    let input = ReceiveInput {
        receiver: root,
        from: Some(LezActor::new(AccountId::new([0x55; 32]), AccountId::new([0x56; 32]))),
        grants: BTreeSet::from([root]),
        pre_state: ActorState::empty(),
        message: borsh::to_vec(&ix).unwrap(),
    };
    let r = catch_unwind(AssertUnwindSafe(|| drop(handle(&input))));
    assert!(panic_text(r.expect_err("a chained call was handled")).contains("another program"));
    // the same call from the transaction itself is handled
    drop(handle(&ReceiveInput { from: None, ..input }));
}

/// A root call that the transaction does not sign for, and an effect that a record actor gets
/// without the PDA grant, are both refused.
#[test]
fn unsigned_calls_and_ungranted_effects_are_refused() {
    let mut c = Chain::with_community();
    let ix = Instruction::SetDetails(SetPointerIx { auth: auth(Rank::SuperAdmin), cid: "c".into(), sha256: h(1) });
    let before = c.snapshot();
    let err = c.deliver(prog(user(A)), BTreeSet::new(), role_accounts(A, &[]), &ix).unwrap_err();
    assert!(err.contains("does not sign"), "{err}");
    assert_eq!(c.states, before);
    let effect = Effect::SetPointer {
        kind: Pointer::Details,
        community_id: community_id(),
        actor: Actor { account: user(A).into_value(), claimed: Rank::SuperAdmin },
        cid: "c".into(),
        sha256: h(1),
        now_ms: NOW,
    };
    let input = ReceiveInput {
        receiver: prog(community_acct()),
        from: Some(prog(user(A))),
        grants: BTreeSet::new(),
        pre_state: ActorState::from(c.state(community_acct()).to_vec()),
        message: borsh::to_vec(&effect).unwrap(),
    };
    let r = catch_unwind(AssertUnwindSafe(|| drop(handle(&input))));
    assert!(panic_text(r.expect_err("an ungranted effect was applied")).contains("no PDA grant"));
}

/// F4: the default build has no probe. Index 1 stays reserved and the program refuses it, with no signer needed to try.
#[cfg(not(feature = "probe"))]
#[test]
fn the_probe_is_not_callable_by_anyone() {
    let p = Probe {
        flags: PROBE_MEMBERS,
        now_ms: 0,
        min_balance: 0,
        leaf_data: vec![],
        index: 0,
        n_leaves: 0,
        proof: vec![],
        root: h(0),
        pk: [0; 32],
        sig: [0; 64],
        msg: vec![],
        salt: h(3),
        n_members: 3,
    };
    let ix = Instruction::Reserved(p);
    assert_eq!(borsh::to_vec(&ix).unwrap()[0], 1, "the slot keeps index 1");
    let members = (0..3).map(|i| derive(member_seed(&h(3), i))).collect();
    let err = Chain::new().deliver(prog(user(OUT)), BTreeSet::new(), members, &ix).expect_err("an unsigned call wrote 3 members");
    assert!(err.contains("reserved"), "{err}");
}
