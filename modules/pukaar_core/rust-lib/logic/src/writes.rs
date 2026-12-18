//! Instruction builders: the bytes and the actors of every chain write. Pure, no network.
//!
//! The reference is `programs/pukaar_communities/guest/src/main.rs` (LEZ v0.4 actor model). The message is the
//! Borsh form of `pukaar_communities_rules::Instruction`. It goes to the root actor `Actor(signer, program)`, which
//! the transaction declares `Signer`. The actors, in this order: the root, the clock actor
//! (`clock_core::clock_actor()`), then the record PDA actors that the instruction touches (the Community, the
//! signer's Member, the Member of every target), with doubles removed, each `Authority::None` (the root
//! grants them from their seeds, the caller grants nothing). The signer pays the fee (O1: the derived account
//! is the one account). The caller reads the chain clock and the claimed rank, and gives them in `Ctx`.
//!
//! The wallet side turns a `Tx` into `send_pub_tx_paid_by(accounts, tx.root, tx.ix, Some(tx.payer))`: one
//! `AccountMention` per `Mention`, `AccountIdentity::Public` where `sign`, `PublicNoSign` elsewhere,
//! `program_account_id` = `Mention::program`.

use crate::chain::{backup_pda, checkpoint_pda, community_pda, member_pda, pda, AccountId};
use crate::event::{sha256, Location, OTHER_LOCATION};
use crate::fetch::{Details, Places, DETAILS_SCHEMA};
use pukaar_communities_rules::{
    seed, AnchorIx, ApproveBatchIx, ApproveEntry, ApproveItem, Auth, CheckpointRecord,
    CreateCommunity, CreateCommunityIx, GateConfig, Instruction, JoinBody, Pointer, ProfileItem,
    Rank, RevokeBatchIx, RevokeItem, Role, RoleItem, SetBackupIx, SetPointerIx, SetProfileBatchIx,
    SetRoleBatchIx, SuperAdminIx, JOIN_BODY_LEN,
};

/// The most items one batch carries. Sized against `rpc::GAS_LIMIT` (see `rpc::GAS_LIMIT`): 5 members
/// cost about 345,000 of the 500,000 gas, so a batch cannot run out of gas and pay its whole declared gas.
pub const BATCH: usize = 5;

/// `clock_core::CLOCK_PROGRAM_ACCOUNT_ID` of LEZ v0.4.1: the account of the clock actor (it ended in 1 in v0.3.1).
pub const CLOCK_ACCOUNT: AccountId = *b"/LEZ/ClockProgramAccount/0000000";

/// The id of the clock program, whose actor state holds the clock account: LEZ v0.4.1
/// `AccountId::from_system_program_name("clock")`, the `system_upgrader` PDA (account `[0xFD; 32]`) of the seed
/// sha256("/LEE/SystemUpgrader/v1/Name" padded to 32 bytes ‖ name padded to 32 bytes).
#[must_use]
pub fn clock_program() -> AccountId {
    const SYSTEM_UPGRADER: AccountId = [0xFD; 32];
    let mut name = [0u8; 32];
    name[..5].copy_from_slice(b"clock");
    pda(
        &SYSTEM_UPGRADER,
        &sha256(&[&b"/LEE/SystemUpgrader/v1/Name\0\0\0\0\0"[..], &name].concat()),
    )
}

/// One actor of a transaction. `program` is the program whose actor state at `id` runs. `sign` is
/// `Authority::Signer` (the transaction's signature authorises it); every other actor is `Authority::None`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Mention {
    pub id: AccountId,
    pub sign: bool,
    pub program: AccountId,
}

impl Mention {
    fn public(id: AccountId, program: AccountId) -> Self {
        Mention {
            id,
            sign: false,
            program,
        }
    }
}

/// A transaction that is ready to send.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Tx {
    /// The Borsh `Instruction`: the root message.
    pub ix: Vec<u8>,
    /// The declared actors. The root actor is `accounts[root]`.
    pub accounts: Vec<Mention>,
    /// The index of the root actor in `accounts`: always the signer's, so always 0.
    pub root: usize,
    /// Pays the fee: the signer.
    pub payer: AccountId,
}

/// What every builder needs from the chain and from the user.
#[derive(Clone, Debug)]
pub struct Ctx {
    pub program: AccountId,
    pub community_id: [u8; 32],
    /// Our LEZ account.
    pub signer: AccountId,
    /// The rank we hold on the chain: a super admin claims `SuperAdmin`.
    pub claimed: Rank,
    /// The `now_ms` claim (`rpc::claim_ms`): the chain clock minus a margin.
    pub now_ms: u64,
}

impl Ctx {
    fn auth(&self) -> Auth {
        Auth {
            community_id: self.community_id,
            now_ms: self.now_ms,
            claimed: self.claimed,
        }
    }

    /// The Community, our Member, then the Member of every target: the accounts of a role instruction.
    fn community_accounts(&self, targets: &[AccountId]) -> Vec<AccountId> {
        let mut v = vec![
            community_pda(&self.program, &self.community_id),
            member_pda(&self.program, &self.community_id, &self.signer),
        ];
        v.extend(
            targets
                .iter()
                .map(|t| member_pda(&self.program, &self.community_id, t)),
        );
        v
    }

    fn tx(&self, ix: Instruction, pdas: Vec<AccountId>) -> Tx {
        let mut accounts = vec![
            Mention {
                id: self.signer,
                sign: true,
                program: self.program,
            },
            Mention::public(CLOCK_ACCOUNT, clock_program()),
        ];
        for id in pdas {
            if !accounts[2..].iter().any(|m| m.id == id) {
                accounts.push(Mention::public(id, self.program));
            }
        }
        Tx {
            ix: borsh::to_vec(&ix).expect("borsh"),
            accounts,
            root: 0,
            payer: self.signer,
        }
    }
}

/// A file in Storage that the chain points to: its CID and the SHA-256 of its bytes.
pub type Pointed = (String, [u8; 32]);

/// `create_community`: the signer makes the community and becomes its first member (Admin and super admin).
pub fn create_community(
    ctx: &Ctx,
    salt: [u8; 32],
    pukaar_key: [u8; 32],
    details: Pointed,
    places: Pointed,
    keyring: Pointed,
) -> Tx {
    let creator = ctx.signer;
    let community_id = seed::community_id(&creator, &salt);
    let args = CreateCommunity {
        creator,
        salt,
        community_id,
        pukaar_key,
        details_cid: details.0,
        details_sha256: details.1,
        places_cid: places.0,
        places_sha256: places.1,
        keyring_cid: keyring.0,
        keyring_sha256: keyring.1,
        gates: GateConfig::default(),
        access_duration_ms: 0,
        renew_window_ms: 0,
    };
    let pdas = vec![
        community_pda(&ctx.program, &community_id),
        member_pda(&ctx.program, &community_id, &creator),
    ];
    ctx.tx(
        Instruction::CreateCommunity(CreateCommunityIx {
            args,
            now_ms: ctx.now_ms,
        }),
        pdas,
    )
}

/// The LEZ account that a join request names.
pub fn requester(item: &ApproveItem) -> Result<AccountId, String> {
    let body: &[u8; JOIN_BODY_LEN] = item.request[..JOIN_BODY_LEN].try_into().expect("162 bytes");
    Ok(JoinBody::parse(body)
        .ok_or("bad join request")?
        .user_account)
}

/// `approve_batch`: `items` are (item, is_new). `roster_len` is the one read from the Community, and the
/// keyring is the new one that holds the Seat of every approved member.
pub fn approve_batch(
    ctx: &Ctx,
    roster_len: u32,
    keyring: Pointed,
    items: Vec<(ApproveItem, bool)>,
) -> Result<Tx, String> {
    let targets = items
        .iter()
        .map(|(i, _)| requester(i))
        .collect::<Result<Vec<_>, _>>()?;
    let items = items
        .into_iter()
        .map(|(item, is_new)| ApproveEntry { item, is_new })
        .collect();
    let ix = ApproveBatchIx {
        auth: ctx.auth(),
        roster_len,
        keyring_cid: keyring.0,
        keyring_sha256: keyring.1,
        items,
    };
    Ok(ctx.tx(
        Instruction::ApproveBatch(ix),
        ctx.community_accounts(&targets),
    ))
}

pub fn set_role_batch(ctx: &Ctx, items: Vec<(AccountId, Role)>) -> Tx {
    let targets: Vec<AccountId> = items.iter().map(|(u, _)| *u).collect();
    let items = items
        .into_iter()
        .map(|(user, role)| RoleItem { user, role })
        .collect();
    ctx.tx(
        Instruction::SetRoleBatch(SetRoleBatchIx {
            auth: ctx.auth(),
            items,
        }),
        ctx.community_accounts(&targets),
    )
}

/// `revoke_batch`: `items` are (account, SHA-256 of the reason text). The text goes to `details.json`.
pub fn revoke_batch(ctx: &Ctx, keyring: Pointed, items: Vec<(AccountId, [u8; 32])>) -> Tx {
    let targets: Vec<AccountId> = items.iter().map(|(u, _)| *u).collect();
    let items = items
        .into_iter()
        .map(|(user, reason_sha256)| RevokeItem {
            user,
            reason_sha256,
        })
        .collect();
    let ix = RevokeBatchIx {
        auth: ctx.auth(),
        keyring_cid: keyring.0,
        keyring_sha256: keyring.1,
        items,
    };
    ctx.tx(
        Instruction::RevokeBatch(ix),
        ctx.community_accounts(&targets),
    )
}

pub fn set_profile_batch(ctx: &Ctx, items: Vec<ProfileItem>) -> Tx {
    let targets: Vec<AccountId> = items.iter().map(|i| i.user).collect();
    ctx.tx(
        Instruction::SetProfileBatch(SetProfileBatchIx {
            auth: ctx.auth(),
            items,
        }),
        ctx.community_accounts(&targets),
    )
}

/// `set_details`, `set_places` or `set_keyring`.
pub fn set_pointer(ctx: &Ctx, kind: Pointer, to: Pointed) -> Tx {
    let ix = SetPointerIx {
        auth: ctx.auth(),
        cid: to.0,
        sha256: to.1,
    };
    let ix = match kind {
        Pointer::Details => Instruction::SetDetails(ix),
        Pointer::Places => Instruction::SetPlaces(ix),
        Pointer::Keyring => Instruction::SetKeyring(ix),
    };
    ctx.tx(ix, ctx.community_accounts(&[]))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SuperOp {
    Add,
    Remove,
    Transfer,
}

/// `super_admin_add`, `super_admin_remove` and `super_admin_transfer`. A remove names no Member.
pub fn super_admin(ctx: &Ctx, op: SuperOp, target: AccountId) -> Tx {
    let ix = SuperAdminIx {
        auth: ctx.auth(),
        target,
    };
    let ix = match op {
        SuperOp::Add => Instruction::SuperAdminAdd(ix),
        SuperOp::Remove => Instruction::SuperAdminRemove(ix),
        SuperOp::Transfer => Instruction::SuperAdminTransfer(ix),
    };
    let targets: &[AccountId] = if op == SuperOp::Remove {
        &[]
    } else {
        &[target]
    };
    ctx.tx(ix, ctx.community_accounts(targets))
}

/// `anchor`: `signer_pk` is the Pukaar key of our Member. The signature fields stay zero: clients
/// check the checkpoint off-chain (as the runner does). Used by 2.5 with the anchor rule of O10.
pub fn anchor(ctx: &Ctx, heads_root: [u8; 32], n_events: u64, signer_pk: [u8; 32]) -> Tx {
    let record = CheckpointRecord {
        community_id: ctx.community_id,
        heads_root,
        n_events,
        signer_pk,
        sig_r: [0; 32],
        sig_s: [0; 32],
    };
    let pdas = vec![
        member_pda(&ctx.program, &ctx.community_id, &ctx.signer),
        checkpoint_pda(&ctx.program, &ctx.community_id, &heads_root),
    ];
    ctx.tx(
        Instruction::Anchor(AnchorIx {
            record,
            now_ms: ctx.now_ms,
        }),
        pdas,
    )
}

/// `set_backup`: our own backup pointer, made by the first backup and overwritten by the next. Any active member may.
pub fn set_backup(ctx: &Ctx, cid: &str, sha256: [u8; 32]) -> Tx {
    let ix = SetBackupIx {
        community_id: ctx.community_id,
        now_ms: ctx.now_ms,
        cid: cid.into(),
        sha256,
    };
    let pdas = vec![
        member_pda(&ctx.program, &ctx.community_id, &ctx.signer),
        backup_pda(&ctx.program, &ctx.community_id, &ctx.signer),
    ];
    ctx.tx(Instruction::SetBackup(ix), pdas)
}

/// The SHA-256 of a revoke reason: the chain keeps it, `details.json` keeps the text.
pub fn reason_hash(reason: &str) -> [u8; 32] {
    sha256(reason.as_bytes())
}

pub fn role_code(r: Role) -> u8 {
    match r {
        Role::Resident => 0,
        Role::Steward => 1,
        Role::Admin => 2,
    }
}

pub fn role_from_code(c: u8) -> Role {
    match c {
        1 => Role::Steward,
        2 => Role::Admin,
        _ => Role::Resident,
    }
}

pub fn parse_role(s: &str) -> Result<Role, String> {
    match s.trim().to_ascii_lowercase().as_str() {
        "resident" => Ok(Role::Resident),
        "steward" => Ok(Role::Steward),
        "admin" => Ok(Role::Admin),
        other => Err(format!(
            "unknown role {other}: use resident, steward or admin"
        )),
    }
}

// ---- the first files of a community ----

/// What the Create form sends: `{"Genesis": {...}}`. It becomes `details.json` and `places.json`.
#[derive(Debug)]
pub struct Genesis {
    pub details: Details,
    pub places: Places,
    /// The name of the admin who creates the community: the first profile.
    pub admin_name: String,
}

/// Parse and check the genesis of a new community. The checks are the ones that the old genesis event had.
pub fn genesis(json: &str) -> Result<Genesis, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|e| e.to_string())?;
    let g = v.get("Genesis").ok_or("not a genesis body")?;
    let text = |k: &str| {
        g.get(k)
            .and_then(|x| x.as_str())
            .map(|s| s.trim().to_string())
            .ok_or_else(|| format!("missing {k}"))
    };
    let num = |k: &str| {
        g.get(k)
            .and_then(|x| x.as_u64())
            .and_then(|n| u32::try_from(n).ok())
            .ok_or_else(|| format!("missing or bad {k}"))
    };
    let (name, admin_name) = (text("name")?, text("admin_name")?);
    if admin_name.is_empty() {
        return Err("the admin must be named".into());
    }
    if name.is_empty() {
        return Err("the community needs a name".into());
    }
    let categories: Vec<String> =
        serde_json::from_value(g.get("categories").cloned().unwrap_or_default())
            .map_err(|_| "bad types")?;
    let categories: Vec<String> = categories.iter().map(|c| c.trim().to_string()).collect();
    if categories.is_empty() {
        return Err("add at least one type".into());
    }
    if categories.iter().any(|c| c.is_empty()) {
        return Err("a type cannot be empty".into());
    }
    if let Some(c) = categories
        .iter()
        .enumerate()
        .find(|(i, c)| categories[..*i].contains(c))
    {
        return Err(format!("type {} is listed twice", c.1));
    }
    let locations: Vec<Location> =
        serde_json::from_value(g.get("locations").cloned().unwrap_or_default())
            .map_err(|_| "bad places")?;
    let mut places = Places::new(vec![]);
    for l in &locations {
        apply_place_op(&mut places, &PlaceOp::Add(l.clone()))
            .map_err(|e| e.replace("is used already", "is used twice"))?;
    }
    let details = Details {
        schema: DETAILS_SCHEMA.into(),
        name,
        categories,
        sla_ack_h: num("sla_ack_h")?,
        sla_fix_h: num("sla_fix_h")?,
        max_open_per_author: num("max_open_per_author")?,
        revoke_reasons: Default::default(),
    };
    Ok(Genesis {
        details,
        places,
        admin_name,
    })
}

// ---- places.json edits ----

/// One edit of `places.json`. `Retire` and `Remove` both move the place to `retired` (hidden, the
/// signed events stay), `Restore` brings it back.
// ponytail: format 2 has no 30-day removal window, so `remove` hides like `retire` and `undo_remove`
// restores. Add a removal date to Places if the window comes back.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum PlaceOp {
    Add(Location),
    Edit(Location),
    Retire(String),
    Restore(String),
}

fn trimmed(l: &Location) -> Location {
    Location {
        code: l.code.trim().into(),
        label: l.label.trim().into(),
        area: l.area.trim().into(),
    }
}

/// A place needs a code and a name; the area is optional. "other" is the code of a place that is not on the list.
pub fn check_place(l: &Location) -> Result<(), String> {
    let l = trimmed(l);
    if l.code.is_empty() {
        return Err("every place needs a code".into());
    }
    if l.code == OTHER_LOCATION {
        return Err(format!(
            "the code {OTHER_LOCATION} is reserved for places not on the list"
        ));
    }
    if l.label.is_empty() {
        return Err(format!("place {} needs a name", l.code));
    }
    Ok(())
}

/// Apply one edit. A code is an identity: an edit changes the name and the area, never the code.
pub fn apply_place_op(p: &mut Places, op: &PlaceOp) -> Result<(), String> {
    let find = |v: &[Location], code: &str| v.iter().position(|l| l.code == code.trim());
    match op {
        PlaceOp::Add(l) => {
            check_place(l)?;
            let l = trimmed(l);
            if find(&p.places, &l.code)
                .or_else(|| find(&p.retired, &l.code))
                .is_some()
            {
                return Err(format!("place code {} is used already", l.code));
            }
            p.places.push(l);
        }
        PlaceOp::Edit(l) => {
            check_place(l)?;
            let l = trimmed(l);
            let list = if find(&p.places, &l.code).is_some() {
                &mut p.places
            } else {
                &mut p.retired
            };
            let i = find(list, &l.code).ok_or_else(|| format!("no place {}", l.code))?;
            list[i] = l;
        }
        PlaceOp::Retire(code) => {
            let i = find(&p.places, code).ok_or_else(|| format!("no active place {code}"))?;
            let l = p.places.remove(i);
            p.retired.push(l);
        }
        PlaceOp::Restore(code) => {
            let i = find(&p.retired, code).ok_or_else(|| format!("{code} is not retired"))?;
            let l = p.retired.remove(i);
            p.places.push(l);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::chain::b58;
    use pukaar_communities_rules::{ApproveItem, JOIN_REQ_LEN};

    const PROGRAM: AccountId = [7; 32];
    const SIGNER: AccountId = [1; 32];
    const COMMUNITY: [u8; 32] = [9; 32];

    fn ctx() -> Ctx {
        Ctx {
            program: PROGRAM,
            community_id: COMMUNITY,
            signer: SIGNER,
            claimed: Rank::SuperAdmin,
            now_ms: 1_700_000_000_000,
        }
    }

    fn ptr(n: u8) -> Pointed {
        (format!("cid{n}"), [n; 32])
    }

    /// The runner builds each instruction as `borsh::to_vec(&Instruction::X(..))` with these fields
    /// (`runner/src/main.rs`, `run` and `Cx::send`). The runner cannot print instruction bytes without
    /// a wallet and a node, so the expected bytes are built here by hand from the same rules types, and
    /// the first bytes of each are pinned: a change of the rules crate (a new deploy) breaks them.
    fn by_hand(ix: Instruction) -> Vec<u8> {
        borsh::to_vec(&ix).unwrap()
    }

    fn auth() -> Auth {
        Auth {
            community_id: COMMUNITY,
            now_ms: 1_700_000_000_000,
            claimed: Rank::SuperAdmin,
        }
    }

    #[test]
    fn instruction_bytes_equal_the_runner_construction() {
        let c = ctx();
        let salt = [5; 32];
        let t = create_community(&c, salt, [0xAA; 32], ptr(1), ptr(2), ptr(3));
        let args = CreateCommunity {
            creator: SIGNER,
            salt,
            community_id: seed::community_id(&SIGNER, &salt),
            pukaar_key: [0xAA; 32],
            details_cid: "cid1".into(),
            details_sha256: [1; 32],
            places_cid: "cid2".into(),
            places_sha256: [2; 32],
            keyring_cid: "cid3".into(),
            keyring_sha256: [3; 32],
            gates: GateConfig::default(),
            access_duration_ms: 0,
            renew_window_ms: 0,
        };
        assert_eq!(
            t.ix,
            by_hand(Instruction::CreateCommunity(CreateCommunityIx {
                args,
                now_ms: c.now_ms
            }))
        );
        // variant index 2 (Anchor 0, Reserved 1, CreateCommunity 2), then the creator
        assert_eq!(&t.ix[..5], &[2, 1, 1, 1, 1]);

        let item = RoleItem {
            user: [4; 32],
            role: Role::Steward,
        };
        let t = set_role_batch(&c, vec![([4; 32], Role::Steward)]);
        assert_eq!(
            t.ix,
            by_hand(Instruction::SetRoleBatch(SetRoleBatchIx {
                auth: auth(),
                items: vec![item]
            }))
        );
        assert_eq!(t.ix[0], 7);

        let t = revoke_batch(&c, ptr(4), vec![([4; 32], [8; 32])]);
        let ix = RevokeBatchIx {
            auth: auth(),
            keyring_cid: "cid4".into(),
            keyring_sha256: [4; 32],
            items: vec![RevokeItem {
                user: [4; 32],
                reason_sha256: [8; 32],
            }],
        };
        assert_eq!(t.ix, by_hand(Instruction::RevokeBatch(ix)));
        assert_eq!(t.ix[0], 8);

        let pi = ProfileItem {
            user: [4; 32],
            cid: "p".into(),
            sha256: [6; 32],
            version: 3,
        };
        let t = set_profile_batch(&c, vec![pi.clone()]);
        assert_eq!(
            t.ix,
            by_hand(Instruction::SetProfileBatch(SetProfileBatchIx {
                auth: auth(),
                items: vec![pi]
            }))
        );
        assert_eq!(t.ix[0], 9);

        for (kind, ix_of, idx) in [
            (
                Pointer::Details,
                Instruction::SetDetails as fn(SetPointerIx) -> Instruction,
                3u8,
            ),
            (Pointer::Places, Instruction::SetPlaces, 4),
            (Pointer::Keyring, Instruction::SetKeyring, 5),
        ] {
            let t = set_pointer(&c, kind, ptr(5));
            assert_eq!(
                t.ix,
                by_hand(ix_of(SetPointerIx {
                    auth: auth(),
                    cid: "cid5".into(),
                    sha256: [5; 32]
                }))
            );
            assert_eq!(t.ix[0], idx);
        }

        for (op, ix_of, idx) in [
            (
                SuperOp::Add,
                Instruction::SuperAdminAdd as fn(SuperAdminIx) -> Instruction,
                10u8,
            ),
            (SuperOp::Remove, Instruction::SuperAdminRemove, 11),
            (SuperOp::Transfer, Instruction::SuperAdminTransfer, 12),
        ] {
            let t = super_admin(&c, op, [4; 32]);
            assert_eq!(
                t.ix,
                by_hand(ix_of(SuperAdminIx {
                    auth: auth(),
                    target: [4; 32]
                }))
            );
            assert_eq!(t.ix[0], idx);
        }

        let t = anchor(&c, [3; 32], 12, [0xCC; 32]);
        let record = CheckpointRecord {
            community_id: COMMUNITY,
            heads_root: [3; 32],
            n_events: 12,
            signer_pk: [0xCC; 32],
            sig_r: [0; 32],
            sig_s: [0; 32],
        };
        assert_eq!(
            t.ix,
            by_hand(Instruction::Anchor(AnchorIx {
                record,
                now_ms: c.now_ms
            }))
        );
        assert_eq!(t.ix[0], 0);
    }

    #[test]
    fn approve_batch_names_the_requester_and_the_claims() {
        let c = ctx();
        let (ed, lez) = (
            ed25519_dalek::SigningKey::from_bytes(&[3; 32]),
            crate::lezkey::derive_lez_secret(&[3; 32]),
        );
        let request = crate::joinreq::build(&ed, &lez, COMMUNITY, 1, 2).to_vec();
        let item = ApproveItem {
            request: request.clone().try_into().unwrap(),
            role: Role::Resident,
            profile_cid: "pc".into(),
            profile_sha256: [2; 32],
            profile_version: 1,
        };
        assert_eq!(request.len(), JOIN_REQ_LEN);
        let t = approve_batch(&c, 4, ptr(6), vec![(item.clone(), true)]).unwrap();
        let ix = ApproveBatchIx {
            auth: auth(),
            roster_len: 4,
            keyring_cid: "cid6".into(),
            keyring_sha256: [6; 32],
            items: vec![ApproveEntry { item, is_new: true }],
        };
        assert_eq!(t.ix, by_hand(Instruction::ApproveBatch(ix)));
        assert_eq!(t.ix[0], 6);
        // The target Member is the PDA of the account that the request names.
        let user = crate::lezkey::lez_account_id(&lez);
        assert!(t
            .accounts
            .iter()
            .any(|m| m.id == member_pda(&PROGRAM, &COMMUNITY, &user)));
    }

    #[test]
    fn actors_follow_the_guest_interface() {
        let c = ctx();
        let t = set_role_batch(
            &c,
            vec![
                ([4; 32], Role::Admin),
                ([4; 32], Role::Steward),
                (SIGNER, Role::Admin),
            ],
        );
        let ids: Vec<AccountId> = t.accounts.iter().map(|m| m.id).collect();
        assert_eq!(t.root, 0);
        assert_eq!(ids[0], SIGNER, "the root actor is the signer's");
        assert_eq!(ids[1], CLOCK_ACCOUNT);
        assert_eq!(ids[2], community_pda(&PROGRAM, &COMMUNITY));
        assert_eq!(ids[3], member_pda(&PROGRAM, &COMMUNITY, &SIGNER));
        assert_eq!(ids[4], member_pda(&PROGRAM, &COMMUNITY, &[4; 32]));
        assert_eq!(ids.len(), 5, "doubles are removed");
        // Only the root signs. Every actor is declared with the program whose state it runs.
        assert_eq!((t.accounts[0].sign, t.accounts[0].program), (true, PROGRAM));
        assert_eq!(
            (t.accounts[1].sign, t.accounts[1].program),
            (false, clock_program())
        );
        assert!(t.accounts[2..]
            .iter()
            .all(|m| !m.sign && m.program == PROGRAM));
        assert_eq!(t.payer, SIGNER);
        // remove names no target Member
        assert_eq!(super_admin(&c, SuperOp::Remove, [4; 32]).accounts.len(), 4);
        assert_eq!(super_admin(&c, SuperOp::Add, [4; 32]).accounts.len(), 5);
        // anchor: our Member, then the checkpoint
        let a = anchor(&c, [3; 32], 1, [0; 32]);
        assert_eq!(a.accounts[2].id, member_pda(&PROGRAM, &COMMUNITY, &SIGNER));
        assert_eq!(
            a.accounts[3].id,
            checkpoint_pda(&PROGRAM, &COMMUNITY, &[3; 32])
        );
    }

    #[test]
    fn the_clock_actor_is_the_one_of_lez_v0_4_1() {
        // `clock_core::clock_actor()`: the account `/LEZ/ClockProgramAccount/0000000` (ends in 0 since v0.4) in the
        // actor state of the clock's system program, `from_system_program_name("clock")`. The base58 is what the
        // live testnet (zone 52a0e231...) holds the clock under.
        assert_eq!(&CLOCK_ACCOUNT[..], b"/LEZ/ClockProgramAccount/0000000");
        assert_eq!(
            b58(&CLOCK_ACCOUNT),
            "4BdcjoXkq786TMWcBGGHqcxeLYMZmn17rL4eM9ZyRWNT"
        );
        assert_eq!(
            b58(&clock_program()),
            "7timEoFDdtDAjQdKWNB5GFAHBAtZy6j1hfu6UKvjoki2"
        );
    }

    #[test]
    fn place_edits() {
        let l = |c: &str| Location {
            code: c.into(),
            label: "Tap".into(),
            area: "Water".into(),
        };
        let mut p = Places::new(vec![l("W-01")]);
        apply_place_op(&mut p, &PlaceOp::Add(l(" W-02 "))).unwrap();
        assert_eq!(p.places[1].code, "W-02");
        assert!(
            apply_place_op(&mut p, &PlaceOp::Add(l("W-01"))).is_err(),
            "a code is used once"
        );
        assert!(apply_place_op(&mut p, &PlaceOp::Add(l("other"))).is_err());
        assert!(apply_place_op(
            &mut p,
            &PlaceOp::Add(Location {
                code: "X".into(),
                label: " ".into(),
                area: "g".into()
            })
        )
        .is_err());
        apply_place_op(&mut p, &PlaceOp::Retire("W-01".into())).unwrap();
        assert_eq!((p.places.len(), p.retired.len()), (1, 1));
        assert!(
            apply_place_op(&mut p, &PlaceOp::Add(l("W-01"))).is_err(),
            "a retired code stays taken"
        );
        let mut e = l("W-01");
        e.label = "New".into();
        apply_place_op(&mut p, &PlaceOp::Edit(e)).unwrap();
        assert_eq!(p.retired[0].label, "New");
        apply_place_op(&mut p, &PlaceOp::Restore("W-01".into())).unwrap();
        assert_eq!((p.places.len(), p.retired.len()), (2, 0));
        assert!(apply_place_op(&mut p, &PlaceOp::Restore("W-01".into())).is_err());
        assert!(apply_place_op(&mut p, &PlaceOp::Retire("nope".into())).is_err());
    }

    #[test]
    fn area_is_optional_and_old_group_key_parses() {
        let old: Location = serde_json::from_str(r#"{"code":"W-01","label":"Tap","group":"Water"}"#).unwrap();
        assert_eq!(old.area, "Water");
        assert!(serde_json::to_string(&old).unwrap().contains("\"area\":\"Water\""));
        let bare: Location = serde_json::from_str(r#"{"code":"W-01","label":"Tap"}"#).unwrap();
        assert_eq!(bare.area, "");
        check_place(&bare).unwrap();
    }

    #[test]
    fn genesis_is_checked() {
        let ok = r#"{"Genesis":{"name":" Dhun ","admin_name":"Asha","categories":["water","bins"],"locations":[{"code":"W-01","label":"Tap","area":"Water"}],"sla_ack_h":24,"sla_fix_h":72,"max_open_per_author":5}}"#;
        let g = genesis(ok).unwrap();
        assert_eq!(
            (
                g.details.name.as_str(),
                g.admin_name.as_str(),
                g.places.places.len()
            ),
            ("Dhun", "Asha", 1)
        );
        assert_eq!(g.details.max_open_per_author, 5);
        let bad = |from: &str, to: &str| genesis(&ok.replace(from, to)).unwrap_err();
        assert!(bad("\"Asha\"", "\" \"").contains("named"));
        assert!(bad("\" Dhun \"", "\"\"").contains("name"));
        assert!(bad("[\"water\",\"bins\"]", "[]").contains("type"));
        assert!(bad("[\"water\",\"bins\"]", "[\"water\",\"water\"]").contains("twice"));
        assert!(bad("\"W-01\"", "\"other\"").contains("reserved"));
        assert!(bad("\"sla_fix_h\":72", "\"sla_fix_h\":-1").contains("sla_fix_h"));
        let twice = ok.replace(
            "}],",
            "},{\"code\":\"W-01\",\"label\":\"x\",\"area\":\"y\"}],",
        );
        assert!(genesis(&twice).unwrap_err().contains("used twice"));
        assert!(genesis("{}").is_err() && genesis("nope").is_err());
    }

    #[test]
    fn set_backup_is_the_runner_instruction_on_our_member_and_our_pointer() {
        let t = set_backup(&ctx(), "cidone", [3; 32]);
        let ix = SetBackupIx {
            community_id: COMMUNITY,
            now_ms: 1_700_000_000_000,
            cid: "cidone".into(),
            sha256: [3; 32],
        };
        assert_eq!(t.ix, by_hand(Instruction::SetBackup(ix)));
        assert_eq!(t.ix[0], 13, "the index of the instruction never moves");
        // root, clock, then our Member and our pointer (the order of the runner)
        assert_eq!(
            (t.accounts[2].id, t.accounts[3].id),
            (
                member_pda(&PROGRAM, &COMMUNITY, &SIGNER),
                backup_pda(&PROGRAM, &COMMUNITY, &SIGNER)
            )
        );
        assert_eq!(t.accounts.len(), 4);
    }

    #[test]
    fn roles_and_reasons() {
        for r in [Role::Resident, Role::Steward, Role::Admin] {
            assert_eq!(role_from_code(role_code(r)), r);
        }
        assert_eq!(parse_role(" Steward ").unwrap(), Role::Steward);
        assert!(parse_role("boss").is_err());
        assert_eq!(reason_hash("x"), sha256(b"x"));
    }
}
