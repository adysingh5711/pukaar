//! The `Community` and `Member` records, the PDA seeds and the join request body.
//!
//! Layouts are Borsh, as `CheckpointRecord`. Enums are append-only: a new variant goes at the end,
//! so the bytes of every record written before stay valid. P3 and P4 fill fields that P1 leaves
//! at their zero value; they add no field.

use crate::{RuleError, sha};
use borsh::{BorshDeserialize, BorshSerialize};

/// A LEZ account id: the 32 bytes of `lee_core::account::AccountId` (Borsh `{ value: [u8; 32] }`).
pub type AccountId = [u8; 32];

/// The `version` byte of every record that this crate writes.
pub const RECORD_VERSION: u8 = 1;

/// The longest CID a record holds, in bytes. A CID is ASCII letters and digits (base32 or base58).
/// CIDv1 base32 of a SHA-256 is 59 bytes, so 128 leaves room for longer multihashes.
pub const CID_MAX: usize = 128;

/// LEZ v0.3.1 `DATA_MAX_LENGTH`: 100 KiB per shard. LEZ v0.4 has no actor state cap; Pukaar keeps this budget.
pub const SHARD_MAX: usize = 100 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, BorshSerialize, BorshDeserialize)]
pub enum Role {
    Resident,
    Steward,
    Admin,
}

/// Stored status. P4 appends `OnNotice` and `Expired`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum MemberStatus {
    Active,
    Removed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum NoticeOutcome {
    Steward,
    Remove,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Notice {
    pub outcome: NoticeOutcome,
    pub deadline_ms: u64,
    pub by: AccountId,
    pub reason_sha256: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Revocation {
    pub by: AccountId,
    pub at_ms: u64,
    pub reason_sha256: [u8; 32],
}

/// An admin record that a gate passed. It holds no amount (Decision 10).
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Attestation {
    pub gate_id: u8,
    pub at_ms: u64,
    pub by: AccountId,
}

pub const GATE_NATIVE: u8 = 0;
pub const GATE_TOKEN: u8 = 1;
pub const GATE_NFT: u8 = 2;

#[derive(Debug, Clone, Copy, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub enum GateMode {
    OnChain,
    Attested,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct TokenGate {
    pub definition: AccountId,
    pub min: u128,
    pub mode: GateMode,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct NftGate {
    pub definition: AccountId,
    pub mode: GateMode,
}

/// Every gate is off (`None`) in P1. P3 switches them on.
#[derive(Debug, Clone, Default, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct GateConfig {
    pub native_min: Option<u128>,
    pub token: Option<TokenGate>,
    pub nft: Option<NftGate>,
    pub token_program: Option<AccountId>,
    pub ata_program: Option<AccountId>,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Community {
    pub version: u8,
    pub community_id: [u8; 32],
    pub creator: AccountId,
    pub salt: [u8; 32],
    pub super_admins: [Option<AccountId>; 2],
    pub details_cid: String,
    pub details_sha256: [u8; 32],
    pub places_cid: String,
    pub places_sha256: [u8; 32],
    pub key_epoch: u64,
    pub keyring_cid: String,
    pub keyring_sha256: [u8; 32],
    pub gates: GateConfig,
    /// 0 means no expiry. Always 0 in P1.
    pub access_duration_ms: u64,
    pub renew_window_ms: u64,
    pub roster_len: u32,
    pub created_at_ms: u64,
    pub updated_at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct Member {
    pub version: u8,
    pub community_id: [u8; 32],
    /// The LEZ account of the user (one per user, all communities).
    pub user: AccountId,
    /// The ed25519 Pukaar key, from the join request.
    pub pukaar_key: [u8; 32],
    /// A super admin holds `Admin` here; the super admin slots are in `Community`.
    pub role: Role,
    pub status: MemberStatus,
    pub granted_by: AccountId,
    pub granted_at_ms: u64,
    /// 0 means never.
    pub expires_at_ms: u64,
    pub notice: Option<Notice>,
    pub revoked: Option<Revocation>,
    pub rights_override: u32,
    pub profile_cid: String,
    pub profile_sha256: [u8; 32],
    pub profile_version: u64,
    pub gate_attestation: Option<Attestation>,
    pub request_id: [u8; 32],
    /// The anchor time of the join request (P3). 0 in P1: P1 has no `anchor_requests`.
    pub requested_at_ms: u64,
    pub last_req_nonce: u64,
}

/// The backup pointer of one member: where the encrypted meetings backup is in Storage. One record per
/// (community, user), at a fixed address. Each backup overwrites it. It names no meeting.
#[derive(Debug, Clone, PartialEq, Eq, BorshSerialize, BorshDeserialize)]
pub struct BackupPointer {
    pub version: u8,
    pub community_id: [u8; 32],
    pub user: AccountId,
    pub cid: String,
    pub sha256: [u8; 32],
    /// 1 for the first backup, +1 for each overwrite.
    pub rev: u64,
    pub updated_at_ms: u64,
}

impl Community {
    pub fn encode(&self) -> Vec<u8> {
        borsh::to_vec(self).expect("borsh serialization is infallible")
    }

    /// `None` unless `bytes` is exactly one record.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        borsh::from_slice(bytes).ok()
    }

    pub fn is_super(&self, a: &AccountId) -> bool {
        self.super_admins.contains(&Some(*a))
    }
}

impl Member {
    pub fn encode(&self) -> Vec<u8> {
        borsh::to_vec(self).expect("borsh serialization is infallible")
    }

    /// `None` unless `bytes` is exactly one record.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        borsh::from_slice(bytes).ok()
    }
}

impl BackupPointer {
    pub fn encode(&self) -> Vec<u8> {
        borsh::to_vec(self).expect("borsh serialization is infallible")
    }

    /// `None` unless `bytes` is exactly one record.
    pub fn decode(bytes: &[u8]) -> Option<Self> {
        borsh::from_slice(bytes).ok()
    }
}

/// A CID is 1 to `CID_MAX` ASCII letters and digits.
pub fn check_cid(cid: &str) -> Result<(), RuleError> {
    let ok = !cid.is_empty() && cid.len() <= CID_MAX && cid.bytes().all(|b| b.is_ascii_alphanumeric());
    if ok { Ok(()) } else { Err(RuleError::BadCid) }
}

// ---- PDA seeds: sha256(domain ‖ parts). The program turns each into an address with
// `AccountId::for_public_pda` (risc0 only), so this crate returns only the seed. ----

pub mod seed {
    use super::AccountId;
    use crate::sha;

    pub const COMMUNITY_ID: &[u8] = b"pukaar/site-id/v1";
    pub const COMMUNITY: &[u8] = b"pukaar/site/v1";
    pub const MEMBER: &[u8] = b"pukaar/member/v1";
    pub const ROSTER: &[u8] = b"pukaar/roster/v1";
    pub const BACKUP: &[u8] = b"pukaar/backup/v1";
    /// Reserved for P3 (`anchor_requests`).
    pub const JOIN_BATCH: &[u8] = b"pukaar/joinbatch/v1";
    /// Reserved for P4 (place removal).
    pub const PLACE_REMOVAL: &[u8] = b"pukaar/place-rm/v1";

    /// sha256("pukaar/site-id/v1" ‖ creator ‖ salt). Not a seed: the id that the other seeds take.
    pub fn community_id(creator: &AccountId, salt: &[u8; 32]) -> [u8; 32] {
        sha(&[COMMUNITY_ID, creator, salt])
    }

    pub fn community(community_id: &[u8; 32]) -> [u8; 32] {
        sha(&[COMMUNITY, community_id])
    }

    pub fn member(community_id: &[u8; 32], user: &AccountId) -> [u8; 32] {
        sha(&[MEMBER, community_id, user])
    }

    pub fn backup(community_id: &[u8; 32], user: &AccountId) -> [u8; 32] {
        sha(&[BACKUP, community_id, user])
    }

    pub fn roster(community_id: &[u8; 32], page: u32) -> [u8; 32] {
        sha(&[ROSTER, community_id, &page.to_le_bytes()])
    }

    pub fn checkpoint(community_id: &[u8; 32], heads_root: &[u8; 32]) -> [u8; 32] {
        crate::checkpoint_seed(community_id, heads_root)
    }

    pub fn join_batch(community_id: &[u8; 32], root: &[u8; 32]) -> [u8; 32] {
        sha(&[JOIN_BATCH, community_id, root])
    }

    pub fn place_removal(community_id: &[u8; 32], code: &str) -> [u8; 32] {
        sha(&[PLACE_REMOVAL, community_id, &sha(&[code.as_bytes()])])
    }
}

// ---- The join request. Fixed layout, big-endian integers. ----

pub const JOIN_DOMAIN: &[u8; 18] = b"pukaar/joinreq/v1\0";
/// 18 domain + 4 * 32 (community_id, user_account, user_schnorr_pk, pukaar_ed_pk) + 8 nonce + 8 valid_until_ms.
pub const JOIN_BODY_LEN: usize = 162;
/// Body + sig_ed (64, ed25519 over the body) + sig_schnorr (64, BIP340 over sha256(body)).
pub const JOIN_REQ_LEN: usize = 290;
const REQ_ID_DOMAIN: &[u8] = b"pukaar/joinreq-id/v1";

// LEZ v0.4.1 public account keys (key rotation): `lee/state_machine/src/signature/{signing_keys,schnorr}.rs`
// and `AccountId::for_initial_key` in `lee/state_machine/core/src/account.rs`.
const ACCOUNT_ID_PREFIX: &[u8; 32] = b"/LEE/v0.3/AccountId/Public/\0\0\0\0\0";
const SCHNORR_ID_PREFIX: &[u8; 32] = b"/LEE/v0.3/AccountId/Public/Schn/";
const SCHNORR_COMMIT_DOMAIN: &[u8; 32] = b"/LEE/v0.3/KeyCommitment/Schnorr/";
const KEY_SEED_DOMAIN: &[u8; 32] = b"/LEE/v0.3/KeySeed/\0\0\0\0\0\0\0\0\0\0\0\0\0\0";
const KEYGEN_DOMAIN: &[u8; 32] = b"/LEE/v0.3/KeyGen/Schnorr/\0\0\0\0\0\0\0";
/// Borsh byte of `KeyType::Schnorr`.
const KEY_TYPE_SCHNORR: u8 = 0;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct JoinBody {
    pub community_id: [u8; 32],
    pub user_account: AccountId,
    /// The account's nonce-0 (initial) key, the one `lez_account_id` binds to `user_account`.
    pub user_schnorr_pk: [u8; 32],
    pub pukaar_ed_pk: [u8; 32],
    pub nonce: u64,
    pub valid_until_ms: u64,
}

impl JoinBody {
    pub fn encode(&self) -> [u8; JOIN_BODY_LEN] {
        let parts: [&[u8]; 7] = [
            JOIN_DOMAIN,
            &self.community_id,
            &self.user_account,
            &self.user_schnorr_pk,
            &self.pukaar_ed_pk,
            &self.nonce.to_be_bytes(),
            &self.valid_until_ms.to_be_bytes(),
        ];
        parts.concat().try_into().expect("162 bytes")
    }

    /// `None` unless `b` is a body with the right domain.
    pub fn parse(b: &[u8; JOIN_BODY_LEN]) -> Option<Self> {
        let f = |i: usize| -> [u8; 32] { b[18 + 32 * i..50 + 32 * i].try_into().expect("32 bytes") };
        let n = |i: usize| u64::from_be_bytes(b[i..i + 8].try_into().expect("8 bytes"));
        (b[..18] == JOIN_DOMAIN[..]).then(|| Self {
            community_id: f(0),
            user_account: f(1),
            user_schnorr_pk: f(2),
            pukaar_ed_pk: f(3),
            nonce: n(146),
            valid_until_ms: n(154),
        })
    }
}

/// The LEZ public account id of the account whose nonce-0 key is the x-only secp256k1 key `pk0`:
/// sha256(PUBLIC_PREFIX ‖ sha256(SCHNORR_PREFIX ‖ commitment(pk0))), LEZ v0.4.1 `AccountId::for_initial_key`.
/// The id never changes when the account rotates its key at a later nonce.
#[must_use]
pub fn lez_account_id(pk0: &[u8; 32]) -> AccountId {
    sha(&[ACCOUNT_ID_PREFIX, &sha(&[SCHNORR_ID_PREFIX, &lez_key_commitment(pk0)])])
}

/// The key commitment that LEZ stores for an x-only Schnorr key: sha256(DS_KEY ‖ pk).
#[must_use]
pub fn lez_key_commitment(pk: &[u8; 32]) -> [u8; 32] {
    sha(&[SCHNORR_COMMIT_DOMAIN, pk])
}

/// The per-nonce Schnorr key seed of a public account secret: sha256(DS_KEY_SEED ‖ secret ‖ 0x00 ‖ nonce as u128 LE).
#[must_use]
pub fn lez_key_seed(secret: &[u8; 32], nonce: u128) -> [u8; 32] {
    sha(&[KEY_SEED_DOMAIN, secret, &[KEY_TYPE_SCHNORR], &nonce.to_le_bytes()])
}

/// Candidate `ctr` (0, 1, ...) for the Schnorr secret key of a key seed: sha256(DS_KEYGEN ‖ seed ‖ ctr).
/// The secret key is the first candidate that is a valid secp256k1 scalar (non-zero, below the order).
#[must_use]
pub fn lez_keygen_candidate(seed: &[u8; 32], ctr: u8) -> [u8; 32] {
    sha(&[KEYGEN_DOMAIN, seed, &[ctr]])
}

/// sha256("pukaar/joinreq-id/v1" ‖ the whole 290-byte request).
pub fn request_id(req: &[u8; JOIN_REQ_LEN]) -> [u8; 32] {
    sha(&[REQ_ID_DOMAIN, req])
}

/// P1 checks of a join request against the target record (`None` before the first approval).
/// It does not verify either signature (O11 is off): the admin app and the auditor do that.
/// `community_id` is the one the program derived the `Community` and `Member` PDAs from.
pub fn check_join_request(
    req: &[u8; JOIN_REQ_LEN],
    community_id: &[u8; 32],
    member: Option<&Member>,
    now_ms: u64,
) -> Result<JoinBody, RuleError> {
    let body = JoinBody::parse(req[..JOIN_BODY_LEN].try_into().expect("162 bytes")).ok_or(RuleError::BadJoinRequest)?;
    if body.community_id != *community_id {
        return Err(RuleError::JoinWrongCommunity);
    }
    if lez_account_id(&body.user_schnorr_pk) != body.user_account {
        return Err(RuleError::KeyBinding);
    }
    if member.is_some_and(|m| m.user != body.user_account || m.community_id != *community_id) {
        return Err(RuleError::WrongRecord);
    }
    if body.nonce <= member.map_or(0, |m| m.last_req_nonce) {
        return Err(RuleError::StaleNonce);
    }
    // The nonce is the client clock in ms (design: nonce = created_ms). Bound it by the chain clock so a forged
    // `u64::MAX` cannot end every later request. A forged nonce can still lock the member for CLOCK_TOLERANCE_MS.
    if body.nonce > now_ms.saturating_add(crate::CLOCK_TOLERANCE_MS) {
        return Err(RuleError::NonceTooHigh);
    }
    if now_ms > body.valid_until_ms {
        return Err(RuleError::JoinExpired);
    }
    Ok(body)
}
