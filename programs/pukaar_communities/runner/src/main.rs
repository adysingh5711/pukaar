//! Host runner for pukaar_communities: one command per instruction. Run `runner --help` for the list.
//! Wallet and sequencer come from the environment:
//!   LEE_WALLET_HOME_DIR  wallet home (use the local one for local work)
//!   LEE_WALLET_PASSWORD  password of that wallet's encrypted storage (empty: unencrypted)
//!   PUKAAR_PROGRAM_ID    header account id of the deployed program (base58): the id `program-loader deploy` prints
//!   PUKAAR_ZONE_ID       64 hex chars: sends need it equal to the sequencer's `getZoneId`, unless the sequencer is loopback (local)
//!   PUKAAR_PAYER         funded public account that pays the fee (base58)
//!   PUKAAR_SIGNER        who signs: a base58 id or `tN` (default: the payer). The wallet must hold its key.
//!
//! The spike sets signer_pk of an anchor to the pukaar key of the signer's Member and leaves sig_r and sig_s at zero: clients verify them off-chain.

use anyhow::{Context as _, Result, anyhow, bail, ensure};
use clock_core::{CLOCK_PROGRAM_ACCOUNT_ID, ClockAccountData, clock_account_id, clock_actor};
use ed25519_dalek::{Signer as _, SigningKey};
use hkdf::Hkdf;
use lee::signature::{PublicAccountSecret, Schnorr, initial_key, public_account_id, signing_key};
use lee::{AccountId, Actor, PrivateKey, Signature};
use lee_core::{account::Nonce, program::PdaSeed};
use pukaar_communities_rules::{
    AnchorIx, ApproveBatchIx, ApproveEntry, ApproveItem, Auth, BackupPointer, CheckpointRecord, Community, CreateCommunity,
    CreateCommunityIx, GateConfig, Instruction, JOIN_REQ_LEN, JoinBody, Member, ProfileItem, Rank, RevokeBatchIx, RevokeItem, Role,
    RoleItem, SetBackupIx, SetPointerIx, SetProfileBatchIx, SetRoleBatchIx, SuperAdminIx, checkpoint_seed, member_seed, merkle_leaf,
    sample_probe, seed,
};
use sequencer_service_rpc::SequencerClient;
use sha2::{Digest as _, Sha256};
use wallet::{AccountIdentity, AccountMention, WalletCore, WalletSequencerClient as _};

type Wallet = WalletCore<SequencerClient>;

const USAGE: &str = "usage: runner <command> [args] [key=value ...]
A `user` is a base58 account id or `tN` (test member N: Pukaar seed = N repeated 32 times, LEZ key derived from it).
Options for every instruction below: now=<ms> (claimed chain time, default the clock), claim=resident|steward|admin|super
(default: read from the chain), bad=pda (swap the last account for a wrong PDA).
Instructions (the signer is PUKAAR_SIGNER; the payer pays):
  create-community <salt_hex>                                  the signer creates a community and becomes its first member
  approve <community> <user>:<role>:<profile_cid>:<version> .. [roster=<n>] [keyring=<cid>]   approve_batch (user must be tN: it signs its join request)
  set-role <community> <user>:<role> ..                        set_role_batch
  revoke <community> <user> .. [keyring=<cid>]                 revoke_batch (key_epoch+1 and the new keyring pointer)
  set-profile <community> <user>:<cid>:<version> ..            set_profile_batch
  set-details|set-places|set-keyring <community> <cid>         the SHA-256 is random test bytes
  super-add|super-remove|super-transfer <community> <user>
  anchor <community> <heads_root_hex> [n_events]               the signer must be an active member
  set-backup <community> <cid>                                 the signer's own backup pointer: made, or overwritten with the new CID
Reads and tools:
  get-community <community> [user]      Community, and the Member of `user` if given
  get-member <community> <user>
  get-checkpoint <community> <heads_root_hex>
  get-backup <community> <user>    the backup pointer of `user` (default: the signer)
  build-join-request <tN|seed_hex> <community> [nonce=<n>] [valid=<ms>]   prints the 290-byte request as hex
  member-key <tN>             prints the LEZ account secret (hex) and account id, for `wallet account import public --secret`
  genesis-key <tN>            prints the genesis `identified.key` (33 bytes hex) that funds test member N in a local sequencer config
  clock                       chain time in ms
  probe <flags> [now=<ms>] [min=<balance>] [members=<n>] [salt=<hex32>] [bad=clock|balance|merkle|sig]   test-only gas probe, needs a guest built with `--features probe` (the default build refuses it)
  block-txs <from_block> <to_block>   serialized size of every tx in those blocks
Every instruction prints the tx hash, its block, and `fee=<lepta>` (payer balance before minus after).
A failed instruction still lands and pays (the wallet is told to allow a reverting simulation): read the state back with get-community and get-member.";

fn id_env(name: &str) -> Result<AccountId> {
    std::env::var(name).with_context(|| format!("set {name}"))?.parse().map_err(|e| anyhow!("{name}: {e:?}"))
}

fn hex32(s: &str) -> Result<[u8; 32]> {
    hex::decode(s)?.try_into().map_err(|_| anyhow!("expected 64 hex chars, got {s}"))
}

/// The wallet from the environment. Reads are unrestricted; sends go through `check_send`. A reverting tx is allowed to land and pay.
async fn open_wallet() -> Result<Wallet> {
    let mut wallet = Wallet::from_env()?;
    wallet.set_allow_revert(true);
    Ok(wallet)
}

/// Whether a tx may be sent: `PUKAAR_ZONE_ID` is set and is the sequencer's `zone`, or, with no pin, the sequencer `host` is loopback.
fn send_decision(pinned: Option<&str>, zone: [u8; 32], host: Option<&str>) -> Result<()> {
    match pinned {
        Some(p) => ensure!(zone == hex32(p)?, "refusing to send: the sequencer's zone is {}, PUKAAR_ZONE_ID is {p}", hex::encode(zone)),
        None => ensure!(
            matches!(host, Some("127.0.0.1" | "localhost" | "[::1]")),
            "refusing to send to the remote sequencer {host:?}: set PUKAAR_ZONE_ID to its zone ({}) to confirm the chain, or use a local sequencer",
            hex::encode(zone)
        ),
    }
    Ok(())
}

/// Runs `send_decision` against the wallet's sequencer. Every tx goes through this before anything is signed.
async fn check_send(wallet: &Wallet) -> Result<()> {
    let zone = wallet.client_owned().get_zone_id().await.map_err(|e| anyhow!("getZoneId: {e}"))?;
    send_decision(std::env::var("PUKAAR_ZONE_ID").ok().as_deref(), zone, wallet.client_url().host_str())
}

/// The chain time the clock account holds, in ms.
async fn clock_ms(wallet: &Wallet) -> Result<u64> {
    let clock = wallet.get_account_view(clock_actor()).await?.context("clock not written")?;
    let state = clock.data.actor_state(clock_account_id());
    ensure!(!state.is_empty(), "clock not written");
    Ok(ClockAccountData::from_bytes(state).timestamp)
}

fn pda(program: &AccountId, seed: [u8; 32]) -> AccountId {
    AccountId::for_public_pda(program, &PdaSeed::new(seed))
}

// ---- test members: the keys of modules/pukaar_core/rust-lib/logic/src/lezkey.rs, from a fixed seed ----

struct Keys {
    ed: SigningKey,
    /// The LEZ public account secret: the root of the per-nonce signing keys.
    secret: PublicAccountSecret,
    /// The Schnorr key at nonce 0, the one that signs a join request.
    schnorr_sk: PrivateKey,
    schnorr_pk: [u8; 32],
    account: AccountId,
}

/// The account secret is HKDF-SHA256(seed, no salt, info "pukaar/lez-key/v1"). LEZ v0.4 derives every signing key from the
/// secret, so any 32 bytes are valid. The account id is as `lez_account_id`.
fn keys(seed: &[u8; 32]) -> Keys {
    let mut out = [0u8; 32];
    Hkdf::<Sha256>::new(None, seed).expand(b"pukaar/lez-key/v1", &mut out).expect("32 bytes fit HKDF-SHA256");
    let secret = PublicAccountSecret::new(out);
    let (schnorr_sk, pk) = signing_key::<Schnorr>(&secret, Nonce(0));
    Keys { ed: SigningKey::from_bytes(seed), schnorr_pk: *pk.value(), account: public_account_id(&secret), schnorr_sk, secret }
}

/// `tN`: the Pukaar seed of test member N.
fn test_seed(spec: &str) -> Option<[u8; 32]> {
    Some([spec.strip_prefix('t')?.parse().ok()?; 32])
}

fn user(spec: &str) -> Result<AccountId> {
    match test_seed(spec) {
        Some(s) => Ok(keys(&s).account),
        None => spec.parse().map_err(|e| anyhow!("user {spec}: {e:?}")),
    }
}

/// The 290-byte join request: body, ed25519 signature of the body, BIP340 signature of sha256(body).
fn join_request(k: &Keys, community_id: [u8; 32], nonce: u64, valid_until_ms: u64) -> Result<[u8; JOIN_REQ_LEN]> {
    let body = JoinBody {
        community_id,
        user_account: k.account.into_value(),
        user_schnorr_pk: k.schnorr_pk,
        pukaar_ed_pk: k.ed.verifying_key().to_bytes(),
        nonce,
        valid_until_ms,
    }
    .encode();
    let sig_schnorr = Signature::new(&k.schnorr_sk, &Sha256::digest(body).into()).value;
    [&body[..], &k.ed.sign(&body).to_bytes(), &sig_schnorr].concat().try_into().map_err(|_| anyhow!("request is not {JOIN_REQ_LEN} bytes"))
}

/// Random test bytes for a SHA-256 field.
fn rnd() -> [u8; 32] {
    static N: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_nanos());
    let n = N.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Sha256::digest([&nanos.to_le_bytes()[..], &n.to_le_bytes()].concat()).into()
}

fn role(s: &str) -> Result<Role> {
    Ok(match s {
        "resident" => Role::Resident,
        "steward" => Role::Steward,
        "admin" => Role::Admin,
        _ => bail!("role {s}: resident|steward|admin"),
    })
}

/// The value of `key=value` among the arguments.
fn opt<'a>(args: &'a [String], k: &str) -> Option<&'a str> {
    args.iter().find_map(|a| a.strip_prefix(k)?.strip_prefix('='))
}

// ---- one transaction ----

struct Cx {
    wallet: Wallet,
    program: AccountId,
    payer: AccountId,
    signer: AccountId,
}

/// A tx that is in a block: its size and the payer's balance around it.
struct Sent {
    tx_bytes: usize,
    before: u128,
    after: u128,
}

impl Cx {
    async fn open() -> Result<Self> {
        let payer = id_env("PUKAAR_PAYER")?;
        let signer = std::env::var("PUKAAR_SIGNER").map_or(Ok(payer), |s| user(&s))?;
        Ok(Self { wallet: open_wallet().await?, program: id_env("PUKAAR_PROGRAM_ID")?, payer, signer })
    }

    /// This program's state of `id`.
    async fn shard(&self, id: AccountId) -> Result<Vec<u8>> {
        let acc = self.wallet.get_account_view(Actor::new(id, self.program)).await?;
        Ok(acc.map_or_else(Vec::new, |a| a.data.actor_state(self.program).to_vec()))
    }

    fn community_pda(&self, community_id: &[u8; 32]) -> AccountId {
        pda(&self.program, seed::community(community_id))
    }

    fn member_pda(&self, community_id: &[u8; 32], user: &AccountId) -> AccountId {
        pda(&self.program, seed::member(community_id, &user.into_value()))
    }

    fn backup_pda(&self, community_id: &[u8; 32], user: &AccountId) -> AccountId {
        pda(&self.program, seed::backup(community_id, &user.into_value()))
    }

    async fn community(&self, community_id: &[u8; 32]) -> Result<Option<Community>> {
        Ok(Community::decode(&self.shard(self.community_pda(community_id)).await?))
    }

    async fn member(&self, community_id: &[u8; 32], user: &AccountId) -> Result<Option<Member>> {
        Ok(Member::decode(&self.shard(self.member_pda(community_id, user)).await?))
    }

    /// The signer's claim: `now` and `claim` from the arguments, else the clock and the rank on the chain.
    async fn auth(&self, community_id: [u8; 32], args: &[String]) -> Result<Auth> {
        let now_ms = match opt(args, "now") {
            Some(n) => n.parse()?,
            None => clock_ms(&self.wallet).await?,
        };
        let claimed = match opt(args, "claim") {
            Some("super") => Rank::SuperAdmin,
            Some(r) => role(r)?.into(),
            None if self.community(&community_id).await?.is_some_and(|s| s.is_super(&self.signer.into_value())) => Rank::SuperAdmin,
            None => self.member(&community_id, &self.signer).await?.map_or(Rank::Resident, |m| m.role.into()),
        };
        Ok(Auth { community_id, now_ms, claimed })
    }

    /// The root actor `Actor(signer, program)`, which signs and is index 0, then the clock if `clock`, then each of `pdas`
    /// once, public and non-signing (what `guest/src/main.rs` lists).
    fn mentions(&self, clock: bool, pdas: &[AccountId]) -> Vec<AccountMention> {
        let on_program = |id| AccountIdentity::PublicNoSign(id).select_program_actor_state(self.program);
        let mut m = vec![AccountIdentity::Public(self.signer).select_program_actor_state(self.program)];
        if clock {
            m.push(AccountIdentity::PublicNoSign(CLOCK_PROGRAM_ACCOUNT_ID).select_program_actor_state(clock_account_id()));
        }
        for (i, p) in pdas.iter().enumerate() {
            if !pdas[..i].contains(p) {
                m.push(on_program(*p));
            }
        }
        m
    }

    /// Send `ix` to the root, paid by the payer, and wait until the tx is in a block. Included does not mean applied:
    /// a failing program still lands, so the caller reads the state back.
    async fn submit(&self, mentions: Vec<AccountMention>, ix: &Instruction) -> Result<Sent> {
        check_send(&self.wallet).await?;
        let before = self.wallet.get_account_balance(self.payer).await?;
        let hash = self
            .wallet
            .send_pub_tx_paid_by(mentions, 0, borsh::to_vec(ix)?, Some(self.payer))
            .await
            .map_err(|e| anyhow!("send failed: {e:?}"))?;
        println!("tx: {hash}");
        let (tx, block) = self.wallet.poll_transaction(hash).await?;
        println!("included in block {block}");
        Ok(Sent { tx_bytes: borsh::to_vec(&tx)?.len(), before, after: self.wallet.get_account_balance(self.payer).await? })
    }

    /// `submit` for the clock and `pdas`; prints the fee. `bad=pda` swaps the last PDA for a wrong one.
    async fn send(&self, mut pdas: Vec<AccountId>, ix: Instruction, args: &[String]) -> Result<()> {
        if opt(args, "bad") == Some("pda") {
            *pdas.last_mut().context("no account to swap")? = self.member_pda(&[0xEE; 32], &AccountId::new([0xEE; 32]));
        }
        let sent = self.submit(self.mentions(true, &pdas), &ix).await?;
        println!("fee={}", sent.before - sent.after);
        Ok(())
    }

    /// A role instruction: the Community and the signer's Member, then the Member of every target.
    async fn send_community(
        &self,
        community_id: [u8; 32],
        targets: &[AccountId],
        args: &[String],
        ix: impl FnOnce(Auth) -> Instruction,
    ) -> Result<()> {
        let mut pdas = vec![self.community_pda(&community_id), self.member_pda(&community_id, &self.signer)];
        pdas.extend(targets.iter().map(|t| self.member_pda(&community_id, t)));
        self.send(pdas, ix(self.auth(community_id, args).await?), args).await
    }
}

/// Send one probe and print the numbers the gas formula needs.
async fn probe(cx: &Cx, rest: &[String]) -> Result<()> {
    let opt = |k: &str| rest.iter().skip(1).find_map(|a| a.strip_prefix(&format!("{k}=")));
    let flags: u8 = rest.first().context("probe needs <flags>")?.parse()?;
    ensure!(flags & 2 == 0, "the balance step is not ported to LEZ v0.4");
    let clock_ms = clock_ms(&cx.wallet).await?;
    let n_members: u16 = opt("members").map_or(Ok(0), str::parse)?;
    let salt = match opt("salt") {
        Some(h) => hex32(h)?,
        None => merkle_leaf(&std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH)?.as_nanos().to_le_bytes()),
    };
    let mut p = sample_probe(flags, opt("now").map_or(Ok(clock_ms), str::parse)?, opt("min").map_or(Ok(1), str::parse)?, n_members, salt);
    match opt("bad") {
        Some("clock") => p.now_ms = clock_ms + 1_000_000,
        Some("balance") => p.min_balance = u128::MAX,
        Some("merkle") => p.root[0] ^= 1,
        Some("sig") => p.msg = vec![1],
        Some(other) => bail!("unknown bad={other}"),
        None => {}
    }
    let member_pdas: Vec<AccountId> =
        if flags & 16 != 0 { (0..n_members).map(|i| pda(&cx.program, member_seed(&salt, i))).collect() } else { vec![] };
    let sent = cx.submit(cx.mentions(flags & 1 != 0, &member_pdas), &Instruction::Probe(p)).await?;
    println!("flags={flags} members={n_members} salt={}", hex::encode(salt));
    println!("tx_bytes={}", sent.tx_bytes);
    println!("payer_before={} payer_after={} fee={}", sent.before, sent.after, sent.before - sent.after);
    if let Some(last) = member_pdas.last() {
        println!("last member shard length: {}", cx.shard(*last).await?.len());
    }
    Ok(())
}

/// `N` fields per item, separated by `:`.
fn items<'a, const N: usize>(pos: &[&'a str]) -> Result<Vec<[&'a str; N]>> {
    pos.iter()
        .map(|s| s.split(':').collect::<Vec<_>>().try_into().map_err(|_| anyhow!("item {s}: expected {N} fields separated by :")))
        .collect()
}

fn users<const N: usize>(items: &[[&str; N]]) -> Result<Vec<AccountId>> {
    items.iter().map(|i| user(i[0])).collect()
}

/// One instruction or read.
async fn run(cx: &Cx, cmd: &str, args: &[String]) -> Result<()> {
    let pos: Vec<&str> = args.iter().filter(|a| !a.contains('=')).map(String::as_str).collect();
    let h = hex32(pos.first().context("missing the first argument, see --help")?)?;
    let rest = &pos[1..];
    let keyring = opt(args, "keyring").unwrap_or("keyringtest").to_string();
    match cmd {
        "create-community" => {
            let (creator, salt) = (cx.signer.into_value(), h);
            let community_id = seed::community_id(&creator, &salt);
            let args_ = CreateCommunity {
                creator,
                salt,
                community_id,
                pukaar_key: [0xAA; 32],
                details_cid: "details1".into(),
                details_sha256: [11; 32],
                places_cid: "places1".into(),
                places_sha256: [12; 32],
                keyring_cid: "keyring1".into(),
                keyring_sha256: [13; 32],
                gates: GateConfig::default(),
                access_duration_ms: 0,
                renew_window_ms: 0,
            };
            println!("community_id: {}", hex::encode(community_id));
            let pdas = vec![cx.community_pda(&community_id), cx.member_pda(&community_id, &cx.signer)];
            cx.send(
                pdas,
                Instruction::CreateCommunity(CreateCommunityIx { args: args_, now_ms: cx.auth(community_id, args).await?.now_ms }),
                args,
            )
            .await
        }
        "approve" => {
            let community = cx.community(&h).await?.context("no such community")?;
            let valid_until_ms = clock_ms(&cx.wallet).await? + 3_600_000;
            let (mut entries, mut targets) = (vec![], vec![]);
            for [who, r, cid, ver] in items::<4>(rest)? {
                let k = keys(&test_seed(who).with_context(|| format!("approve needs a tN user, got {who}"))?);
                let old = cx.member(&h, &k.account).await?;
                let request = join_request(&k, h, old.as_ref().map_or(1, |m| m.last_req_nonce + 1), valid_until_ms)?;
                let item =
                    ApproveItem { request, role: role(r)?, profile_cid: cid.into(), profile_sha256: rnd(), profile_version: ver.parse()? };
                entries.push(ApproveEntry { item, is_new: old.is_none() });
                targets.push(k.account);
            }
            let roster_len = opt(args, "roster").map_or(Ok(community.roster_len), str::parse)?;
            cx.send_community(h, &targets, args, |auth| {
                Instruction::ApproveBatch(ApproveBatchIx { auth, roster_len, keyring_cid: keyring, keyring_sha256: rnd(), items: entries })
            })
            .await
        }
        "set-role" => {
            let it = items::<2>(rest)?;
            let targets = users(&it)?;
            let items =
                it.iter().zip(&targets).map(|([_, r], t)| Ok(RoleItem { user: t.into_value(), role: role(r)? })).collect::<Result<_>>()?;
            cx.send_community(h, &targets, args, |auth| Instruction::SetRoleBatch(SetRoleBatchIx { auth, items })).await
        }
        "revoke" => {
            let targets = users(&items::<1>(rest)?)?;
            let items = targets.iter().map(|t| RevokeItem { user: t.into_value(), reason_sha256: rnd() }).collect();
            cx.send_community(h, &targets, args, |auth| {
                Instruction::RevokeBatch(RevokeBatchIx { auth, keyring_cid: keyring, keyring_sha256: rnd(), items })
            })
            .await
        }
        "set-profile" => {
            let it = items::<3>(rest)?;
            let targets = users(&it)?;
            let items = it
                .iter()
                .zip(&targets)
                .map(|([_, cid, ver], t)| {
                    Ok(ProfileItem { user: t.into_value(), cid: (*cid).into(), sha256: rnd(), version: ver.parse()? })
                })
                .collect::<Result<_>>()?;
            cx.send_community(h, &targets, args, |auth| Instruction::SetProfileBatch(SetProfileBatchIx { auth, items })).await
        }
        "set-details" | "set-places" | "set-keyring" => {
            let ix = |auth| SetPointerIx { auth, cid: rest.first().unwrap_or(&"").to_string(), sha256: rnd() };
            cx.send_community(h, &[], args, |auth| match cmd {
                "set-details" => Instruction::SetDetails(ix(auth)),
                "set-places" => Instruction::SetPlaces(ix(auth)),
                _ => Instruction::SetKeyring(ix(auth)),
            })
            .await
        }
        "super-add" | "super-remove" | "super-transfer" => {
            let target = user(rest.first().context("missing <user>")?)?;
            let sa = |auth| SuperAdminIx { auth, target: target.into_value() };
            let targets: &[AccountId] = if cmd == "super-remove" { &[] } else { &[target] };
            cx.send_community(h, targets, args, |auth| match cmd {
                "super-add" => Instruction::SuperAdminAdd(sa(auth)),
                "super-remove" => Instruction::SuperAdminRemove(sa(auth)),
                _ => Instruction::SuperAdminTransfer(sa(auth)),
            })
            .await
        }
        "anchor" | "get-checkpoint" => {
            let heads_root = hex32(rest.first().context("missing <heads_root_hex>")?)?;
            let cp = pda(&cx.program, checkpoint_seed(&h, &heads_root));
            println!("checkpoint account: {cp}");
            if cmd == "get-checkpoint" {
                let bytes = cx.shard(cp).await?;
                println!("shard length: {}", bytes.len());
                match CheckpointRecord::decode(&bytes) {
                    Some(r) => println!("{r:?}"),
                    None => println!("no record"),
                }
                return Ok(());
            }
            // signer_pk must be the pukaar key of the signer's Member. A stranger has none: the program refuses it.
            let signer_pk = cx.member(&h, &cx.signer).await?.map_or([0; 32], |m| m.pukaar_key);
            let record = CheckpointRecord {
                community_id: h,
                heads_root,
                n_events: rest.get(1).map_or(Ok(0), |n| n.parse())?,
                signer_pk,
                sig_r: [0; 32],
                sig_s: [0; 32],
            };
            let ix = Instruction::Anchor(AnchorIx { record, now_ms: cx.auth(h, args).await?.now_ms });
            cx.send(vec![cx.member_pda(&h, &cx.signer), cp], ix, args).await
        }
        "set-backup" => {
            let ix = SetBackupIx {
                community_id: h,
                now_ms: cx.auth(h, args).await?.now_ms,
                cid: rest.first().context("missing <cid>")?.to_string(),
                sha256: rnd(),
            };
            cx.send(vec![cx.member_pda(&h, &cx.signer), cx.backup_pda(&h, &cx.signer)], Instruction::SetBackup(ix), args).await
        }
        "get-backup" => {
            let who = rest.first().map_or(Ok(cx.signer), |u| user(u))?;
            println!("{:?}", BackupPointer::decode(&cx.shard(cx.backup_pda(&h, &who)).await?));
            Ok(())
        }
        "get-community" => {
            let community = cx.community(&h).await?;
            println!("{community:?}");
            if let Some(s) = community {
                println!("super_admins: {:?}", s.super_admins.map(|a| a.map(|a| AccountId::new(a).to_string())));
            }
            if let Some(u) = rest.first() {
                println!("{:?}", cx.member(&h, &user(u)?).await?);
            }
            Ok(())
        }
        "get-member" => {
            println!("{:?}", cx.member(&h, &user(rest.first().context("missing <user>")?)?).await?);
            Ok(())
        }
        other => bail!("unknown command {other}, see --help"),
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args.as_slice() {
        [] => bail!("{USAGE}"),
        [h] if matches!(h.as_str(), "--help" | "-h" | "help") => println!("{USAGE}"),
        [cmd, who] if cmd == "member-key" => {
            let k = keys(&test_seed(who).context("member-key <tN>")?);
            println!("{} {}", k.secret, k.account);
        }
        [cmd, who] if cmd == "genesis-key" => {
            let k = keys(&test_seed(who).context("genesis-key <tN>")?);
            println!("{}", hex::encode(borsh::to_vec(&initial_key(&k.secret))?));
        }
        [cmd] if cmd == "clock" => println!("{}", clock_ms(&open_wallet().await?).await?),
        [cmd, who, community, rest @ ..] if cmd == "build-join-request" => {
            let seed = test_seed(who).map_or_else(|| hex32(who), Ok)?;
            let valid = match opt(rest, "valid") {
                Some(v) => v.parse()?,
                None => clock_ms(&open_wallet().await?).await? + 3_600_000,
            };
            println!(
                "{}",
                hex::encode(join_request(&keys(&seed), hex32(community)?, opt(rest, "nonce").map_or(Ok(1), str::parse)?, valid)?)
            );
        }
        [cmd, rest @ ..] if cmd == "probe" => probe(&Cx::open().await?, rest).await?,
        [cmd, from, to] if cmd == "block-txs" => {
            let wallet = open_wallet().await?;
            for id in from.parse::<u64>()?..=to.parse()? {
                for tx in wallet.get_block(id).await?.context("no such block")?.body.transactions {
                    println!("block {id} tx_bytes={}", borsh::to_vec(&tx)?.len());
                }
            }
        }
        [cmd, rest @ ..] => run(&Cx::open().await?, cmd, rest).await?,
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use lee::PublicKey;
    use pukaar_communities_rules::{check_join_request, lez_account_id, seed};

    #[test]
    fn send_decision_needs_a_matching_zone_or_a_loopback_sequencer() {
        let (zone, pin) = ([7u8; 32], hex::encode([7u8; 32]));
        assert!(send_decision(Some(&pin), zone, Some("testnet.lez.logos.co")).is_ok());
        assert!(send_decision(Some(&pin), [8; 32], Some("127.0.0.1")).is_err());
        for host in ["127.0.0.1", "localhost", "[::1]"] {
            assert!(send_decision(None, zone, Some(host)).is_ok());
        }
        assert!(send_decision(None, zone, Some("testnet.lez.logos.co")).is_err());
        assert!(send_decision(None, zone, None).is_err());
    }

    #[test]
    fn account_id_is_the_one_the_guest_rules_derive_from_the_nonce_0_key() {
        let k = keys(&std::array::from_fn(|i| i as u8));
        assert_eq!(k.account.into_value(), lez_account_id(&k.schnorr_pk));
        assert_eq!(k.account.to_string(), "CTqcxkpEMYc7DQYVEKe2JPKGbbsiwTZgPRkWccJTbpno");
    }

    #[test]
    fn join_request_passes_the_rules_and_both_signatures_verify() {
        let k = keys(&[3; 32]);
        let community_id = seed::community_id(&[9; 32], &[8; 32]);
        let req = join_request(&k, community_id, 1, 1_000).unwrap();
        let body = check_join_request(&req, &community_id, None, 500).unwrap();
        assert_eq!(body.user_account, k.account.into_value());
        k.ed.verifying_key().verify_strict(&req[..162], &ed25519_dalek::Signature::from_bytes(req[162..226].try_into().unwrap())).unwrap();
        let sig = Signature { value: req[226..].try_into().unwrap() };
        assert!(sig.is_valid_for(&Sha256::digest(&req[..162]).into(), &PublicKey::try_new(k.schnorr_pk).unwrap()));
    }
}
