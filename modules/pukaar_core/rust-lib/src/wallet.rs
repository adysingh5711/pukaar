//! The real `ChainWriter`: the LEZ wallet crate (tag v0.4.1) runs inside this module. It signs and
//! sends the writes itself, so the module needs no `lez_core`. The `ChainWriter` trait, the queue and the
//! builders of the instruction bytes live in `logic`. This file is the only code that talks to the wallet.
//!
//! Rules:
//! - The key lives in memory only. The wallet is built with `new_init_storage` and an EMPTY password (the
//!   wallet then keeps its storage unencrypted and in memory) and `store_persistent_data` is never called, so
//!   no secret reaches the disk. `wallet_config.json` holds the node URL and nothing else. The wallet home is
//!   never `from_env` (that is `~/.lee`).
//! - The wallet is async. One runtime is kept in the writer and the worker thread of `lib.rs` calls
//!   `block_on`. That thread is not inside a runtime.
//! - Every call has a time limit. `poll` makes one request (`get_transaction`), not the wallet loop of
//!   `poll_transaction` (up to 48 s). The queue reads the account back to see a program refusal.
//! - The wallet is built only on the chain whose zone this build pins (`endpoint::confirm_zone`), and signs
//!   for that zone. Any other chain, or no deployed program, is an error from `import_key`: nothing is ever
//!   signed for it.
//! - Gas limit and fee cap are pinned (`GAS_LIMIT`, `max_fee_for`): the wallet then sends at once. It does not
//!   simulate the call first (the wallet's default limit, 10 M, would hold 80 M lepta), so a call that the
//!   program refuses still lands and pays; the queue reads the account back to see it.
//! - A send is never tried twice. In v0.4.1 `ExecutionFailureKind::SequencerError` also covers a transport
//!   failure of the submit itself, which may have reached the node, so it no longer proves that nothing was
//!   sent. A second send would read a newer nonce and could write twice.

use crate::endpoint::{confirm_zone, Pinned};
use lee::signature::PublicAccountSecret;
use lee::AccountId;
use pukaar_logic::queue::{ChainWriter, Poll, SendError};
use pukaar_logic::rpc::{Rpc, GAS_LIMIT};
use pukaar_logic::writes::Tx;
use sequencer_service_rpc::SequencerClient;
use std::future::Future;
use std::path::PathBuf;
use std::sync::Mutex;
use std::time::Duration;
use wallet::config::{SequencerConnectionData, WalletConfigOverrides};
use wallet::{
    max_fee_for, AccountIdentity, AccountMention, ExecutionFailureKind, FeeParams, WalletCore,
};

type Wallet = WalletCore<SequencerClient>;

/// Signing and sending read nonces and fees and then send: a few requests.
const SEND: Duration = Duration::from_secs(30);
/// One request.
const POLL: Duration = Duration::from_secs(15);

pub struct WalletWriter<R> {
    dir: PathBuf,
    rpc: String,
    /// What this build pins, and the node that is asked for its zone before the wallet is built.
    pinned: Pinned,
    probe: R,
    rt: tokio::runtime::Runtime,
    wallet: Mutex<Option<Wallet>>,
    last_error: Mutex<String>,
}

impl<R: Rpc> WalletWriter<R> {
    /// `dir` holds `wallet_config.json` only. `rpc` is the URL of the sequencer, `probe` reads its zone.
    pub fn new(dir: PathBuf, rpc: String, probe: R, pinned: Pinned) -> Self {
        let rt = tokio::runtime::Builder::new_current_thread()
            .enable_all()
            .build()
            .expect("tokio runtime");
        WalletWriter {
            dir,
            rpc,
            pinned,
            probe,
            rt,
            wallet: Mutex::new(None),
            last_error: Mutex::new(String::new()),
        }
    }

    /// The last error of a send or a poll. Empty when there was none. (Only the tests read it: the queue shows
    /// the error of a send in the reason of its entry.)
    #[cfg(test)]
    fn last_error(&self) -> String {
        self.last_error.lock().unwrap().clone()
    }

    fn fail(&self, e: String) {
        *self.last_error.lock().unwrap() = e;
    }

    /// Runs `f` within `limit`. `Err(None)` is the timeout, `Err(Some(e))` the error of `f`.
    fn run<T, E: std::fmt::Display>(
        &self,
        limit: Duration,
        f: impl Future<Output = Result<T, E>>,
    ) -> Result<T, Option<E>> {
        match self
            .rt
            .block_on(async { tokio::time::timeout(limit, f).await })
        {
            Ok(Ok(v)) => Ok(v),
            Ok(Err(e)) => {
                self.fail(format!("{e:#}"));
                Err(Some(e))
            }
            Err(_) => {
                self.fail("timed out".into());
                Err(None)
            }
        }
    }

    /// The wallet, after the zone gate: a chain of another zone, or a node that does not tell, gives an error.
    fn build(&self) -> Result<Wallet, String> {
        let zone = confirm_zone(&self.probe, &self.pinned)?;
        let overrides = WalletConfigOverrides {
            sequencer: Some(SequencerConnectionData {
                sequencer_addr: self.rpc.parse().map_err(|e| format!("bad node url: {e}"))?,
                basic_auth: None,
            }),
            // `ZoneId` is not exported by the wallet or the rpc crate: it is the zone as a hex string.
            zone_id: Some(Some(
                serde_json::from_value(hex::encode(zone).into())
                    .map_err(|e| format!("bad zone id: {e}"))?,
            )),
            ..Default::default()
        };
        // The mnemonic of this throw-away wallet is not used: the only key is the one we import.
        let (mut w, _) = Wallet::new_init_storage(
            self.dir.join("wallet_config.json"),
            self.dir.join("storage.json"),
            Some(overrides),
            "",
        )
        .map_err(|e| format!("wallet start failed: {e:#}"))?;
        w.set_fee_params(FeeParams {
            gas_limit: Some(GAS_LIMIT),
            max_fee: Some(max_fee_for(GAS_LIMIT)),
            ..Default::default()
        });
        Ok(w)
    }

    #[cfg(test)]
    fn has_key(&self, id: [u8; 32]) -> bool {
        let g = self.wallet.lock().unwrap();
        g.as_ref().is_some_and(|w| {
            w.storage()
                .key_chain()
                .pub_account_secret(AccountId::new(id))
                .is_some()
        })
    }
}

/// A transaction actor of the logic crate as the wallet names it: it signs when `sign`, and it selects the actor
/// state of `program` at its account.
fn mention(m: &pukaar_logic::writes::Mention) -> AccountMention {
    let id = AccountId::new(m.id);
    let who = if m.sign {
        AccountIdentity::Public(id)
    } else {
        AccountIdentity::PublicNoSign(id)
    };
    who.select_program_actor_state(AccountId::new(m.program))
}

/// Could the transaction have reached the node although the wallet failed? In v0.4.1 `SequencerError` is a
/// transport failure (of a read before the submit or of the submit itself) and the multi-client error says the
/// same of every client. A refusal of the node (`SequencerClientError`), a build or sign error and the like
/// happen before anything is accepted.
fn reached_node_maybe(e: &ExecutionFailureKind) -> bool {
    matches!(
        e,
        ExecutionFailureKind::SequencerError(_)
            | ExecutionFailureKind::MultiSequencerTransactionSendError
    )
}

impl<R: Rpc> ChainWriter for WalletWriter<R> {
    fn import_key(&self, secret_hex: &str) -> Result<(), String> {
        let secret: PublicAccountSecret = secret_hex
            .parse()
            .map_err(|_| "key import failed: the key is not 64 hex characters")?;
        let mut g = self.wallet.lock().unwrap();
        if g.is_none() {
            *g = Some(self.build()?);
        }
        // Importing the same secret twice replaces the same entry.
        g.as_mut()
            .unwrap()
            .storage_mut()
            .key_chain_mut()
            .add_imported_public_account(secret);
        Ok(())
    }

    fn send(&self, tx: &Tx) -> Result<String, SendError> {
        let g = self.wallet.lock().unwrap();
        let w = g
            .as_ref()
            .ok_or_else(|| SendError::Rejected("the wallet has no key yet".into()))?;
        let send = w.send_pub_tx_paid_by(
            tx.accounts.iter().map(mention).collect(),
            tx.root,
            tx.ix.clone(),
            Some(AccountId::new(tx.payer)),
        );
        self.run(SEND, send)
            .map(|h| h.to_string())
            .map_err(|e| match e {
                None => SendError::Unclear("send failed: timed out".into()),
                Some(e) if reached_node_maybe(&e) => {
                    SendError::Unclear(format!("send failed: {e:#}"))
                }
                Some(e) => SendError::Rejected(format!("send failed: {e:#}")),
            })
    }

    fn poll(&self, tx_hash: &str) -> Poll {
        let g = self.wallet.lock().unwrap();
        let (Some(w), Ok(hash)) = (g.as_ref(), tx_hash.parse()) else {
            return Poll::Pending;
        };
        // Some = in a block, None = not yet. An error is "not yet" and is kept in `last_error`.
        match self.run(POLL, w.get_transaction(hash)) {
            Ok(Some(_)) => Poll::Included,
            _ => Poll::Pending,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::endpoint::testing::Node;
    use crate::endpoint::{NOT_DEPLOYED, ZONE_ID};
    use pukaar_logic::lezkey::{derive_lez_secret, lez_account_id};
    use pukaar_logic::writes::Mention;
    use std::path::Path;
    use std::time::Instant;

    /// A fresh temp folder for `wallet_config.json`, removed by the test.
    fn temp() -> PathBuf {
        let n = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        std::env::temp_dir().join(format!("pukaar-wallet-test-{}-{n}", std::process::id()))
    }

    fn zone() -> [u8; 32] {
        hex::decode(ZONE_ID).unwrap().try_into().unwrap()
    }

    /// A writer on a closed port (no wallet call reaches a node) whose zone probe answers `zone_answer`.
    fn writer_pinned(
        dir: &Path,
        zone_answer: Result<String, String>,
        pinned: Pinned,
    ) -> WalletWriter<Node> {
        WalletWriter::new(
            dir.to_path_buf(),
            "http://127.0.0.1:1".into(),
            Node::new(zone_answer),
            pinned,
        )
    }

    fn writer(dir: &Path, zone_answer: Result<String, String>) -> WalletWriter<Node> {
        writer_pinned(dir, zone_answer, Ok(zone()))
    }

    // Fixed TEST seed 00 01 .. 1f, never a real key.
    fn seed_key() -> ([u8; 32], String) {
        let seed: [u8; 32] = std::array::from_fn(|i| i as u8);
        let sk = *derive_lez_secret(&seed);
        (sk, hex::encode(sk))
    }

    #[test]
    fn imported_secret_gives_the_account_of_lezkey() {
        let dir = temp();
        let w = writer(&dir, Ok(ZONE_ID.into()));
        let (sk, hex_sk) = seed_key();
        w.import_key(&hex_sk).unwrap();
        w.import_key(&hex_sk).unwrap();
        assert!(
            w.has_key(lez_account_id(&sk)),
            "the wallet holds no key for the account of lezkey"
        );
        assert!(!w.has_key([7; 32]));
        assert!(
            !dir.join("storage.json").exists(),
            "the key must not reach the disk"
        );
        std::fs::remove_dir_all(&dir).ok();
    }

    #[test]
    fn another_zone_or_no_answer_builds_no_wallet() {
        let (_, hex_sk) = seed_key();
        let other = "22".repeat(32);
        for (answer, needles) in [
            (Ok(other.clone()), vec![ZONE_ID, other.as_str()]),
            (
                Err("rpc error: method not found".to_string()),
                vec!["method not found"],
            ),
        ] {
            let dir = temp();
            let w = writer(&dir, answer);
            let e = w.import_key(&hex_sk).unwrap_err();
            assert!(
                needles.iter().all(|n| e.contains(n)) && e.contains("LEZ v0.4.1"),
                "{e}"
            );
            assert!(w.send(&tx([1; 32])).is_err(), "no wallet, no send");
            assert!(!dir.exists(), "nothing was created");
        }
    }

    #[test]
    fn no_deployed_program_builds_no_wallet() {
        let dir = temp();
        let w = writer_pinned(&dir, Ok(ZONE_ID.into()), Err(NOT_DEPLOYED.into()));
        assert_eq!(w.import_key(&seed_key().1).unwrap_err(), NOT_DEPLOYED);
        assert!(!dir.exists());
    }

    fn tx(me: [u8; 32]) -> Tx {
        Tx {
            ix: vec![0],
            accounts: vec![Mention {
                id: me,
                sign: true,
                program: [1; 32],
            }],
            root: 0,
            payer: me,
        }
    }

    #[test]
    fn a_mention_signs_or_not_and_selects_its_program() {
        let sign = mention(&Mention {
            id: [3; 32],
            sign: true,
            program: [4; 32],
        });
        let no_sign = mention(&Mention {
            id: [5; 32],
            sign: false,
            program: [6; 32],
        });
        assert!(sign.authorizes && !no_sign.authorizes);
        assert!(
            matches!(sign.identity, AccountIdentity::Public(id) if id == AccountId::new([3; 32]))
        );
        assert_eq!(sign.program_account_id, AccountId::new([4; 32]));
        assert_eq!(no_sign.actor().program_account_id, AccountId::new([6; 32]));
    }

    #[test]
    fn an_unreachable_node_is_an_error_not_a_hang() {
        let dir = temp();
        let w = writer(&dir, Ok(ZONE_ID.into()));
        let (sk, hex_sk) = seed_key();
        assert!(w.import_key("zz").is_err());
        assert!(
            matches!(w.send(&tx([2; 32])), Err(SendError::Rejected(_))),
            "no key yet"
        );
        w.import_key(&hex_sk).unwrap();
        let t = Instant::now();
        // A transport failure may have come after the node took the transaction: unclear, not rejected.
        let err = w.send(&tx(lez_account_id(&sk))).unwrap_err();
        assert!(
            matches!(&err, SendError::Unclear(e) if e.starts_with("send failed: ") && e.len() > 14),
            "{err:?}"
        );
        assert!(matches!(w.poll(&"ab".repeat(32)), Poll::Pending));
        assert!(!w.last_error().is_empty());
        assert!(t.elapsed() < SEND + POLL, "took {:?}", t.elapsed());
        std::fs::remove_dir_all(&dir).ok();
    }
}
