//! Which chain the module talks to and which chain it refuses.
//!
//! One place for the three constants that a deploy changes, and the gate that every chain call goes through:
//! `Gate` asks the node for its zone (`getZoneId`) once and refuses every read and every write when it is not
//! the zone this build was made for, or when no program is deployed yet. The refusal is an ordinary `Err`
//! string, so it shows up where the UI already shows a chain error (`community_info.chain.error`, the `reason` of a
//! queued write, `chain_status.key`).

use pukaar_logic::rpc::{check_zone, HttpRpc, Rpc};
use serde_json::Value;
use std::sync::OnceLock;

/// The JSON-RPC node of the LEZ v0.4.1 testnet. `PUKAAR_LEZ_RPC` overrides it.
pub const LEZ_RPC: &str = "https://testnet.lez.logos.co";

/// The `pukaar_communities` program (base58 account id of its header), once it is deployed on the v0.4.1 testnet:
/// paste the id that `program-loader deploy` prints. Empty means "not deployed yet": the chain is neither read nor
/// written and the UI shows `NOT_DEPLOYED`. `PUKAAR_PROGRAM_ID` overrides it (a local sequencer has its own).
pub const PROGRAM_ID: &str = "pHvbf2mowBszAttFPcQ618cyooCG6UDmTfUAtpHoy96";

/// The zone of the LEZ v0.4.1 testnet: every signature is bound to it, so this build must not talk to any other
/// chain. `PUKAAR_ZONE_ID` (64 hex characters) overrides it, which a local sequencer needs: its zone is its own.
pub const ZONE_ID: &str = "52a0e23142834d7fd34215a14622015982d3c0b2e5c0252a74addf9bb6671bcb";

pub const NOT_DEPLOYED: &str = "the Pukaar program is not deployed on this chain yet";

fn env_or(name: &str, default: &str) -> String {
    std::env::var(name).unwrap_or_else(|_| default.to_string())
}

pub fn rpc_url() -> String {
    env_or("PUKAAR_LEZ_RPC", LEZ_RPC)
}

fn parse_program(id: &str) -> Result<[u8; 32], String> {
    if id.is_empty() {
        return Err(NOT_DEPLOYED.into());
    }
    bs58::decode(id)
        .into_vec()
        .ok()
        .and_then(|v| v.try_into().ok())
        .ok_or_else(|| "PUKAAR_PROGRAM_ID is not a base58 account id".into())
}

/// The program id, or why there is none (`NOT_DEPLOYED`, or a bad `PUKAAR_PROGRAM_ID`).
pub fn program_id() -> Result<[u8; 32], String> {
    parse_program(&env_or("PUKAAR_PROGRAM_ID", PROGRAM_ID))
}

fn parse_zone(zone: &str) -> Result<[u8; 32], String> {
    hex::decode(zone)
        .ok()
        .and_then(|v| v.try_into().ok())
        .ok_or_else(|| "PUKAAR_ZONE_ID is not 64 hex characters".into())
}

/// The zone this build requires.
pub fn zone_id() -> Result<[u8; 32], String> {
    parse_zone(&env_or("PUKAAR_ZONE_ID", ZONE_ID))
}

/// What the build pins: the zone it requires, or the reason that the chain may not be used at all (no program
/// deployed, a bad id in the environment).
pub type Pinned = Result<[u8; 32], String>;

pub fn pinned() -> Pinned {
    program_id().and_then(|_| zone_id())
}

/// The pinned zone, once the node confirms that it runs it. The `Err` is the text for the user: the pinned
/// refusal as it is (no network call), or the zone that the node runs instead.
pub fn confirm_zone(rpc: &dyn Rpc, pinned: &Pinned) -> Result<[u8; 32], String> {
    let zone = pinned.as_ref().map_err(String::clone)?;
    check_zone(rpc, zone).map_err(|e| {
        format!("{e}. This Pukaar build needs LEZ v0.4.1, so it does not read from or write to this chain")
    })?;
    Ok(*zone)
}

/// An `Rpc` that first confirms the pinned zone (`confirm_zone`, once) and then passes every call on.
pub struct Gate<R> {
    inner: R,
    pinned: Pinned,
    verdict: OnceLock<Result<(), String>>,
}

impl Gate<HttpRpc> {
    /// The node, the program and the zone as the environment and the constants say.
    pub fn from_env() -> Self {
        Gate::new(HttpRpc::new(&rpc_url()), pinned())
    }
}

impl<R: Rpc> Gate<R> {
    pub fn new(inner: R, pinned: Pinned) -> Self {
        Gate {
            inner,
            pinned,
            verdict: OnceLock::new(),
        }
    }

    fn verdict(&self) -> &Result<(), String> {
        self.verdict
            .get_or_init(|| confirm_zone(&self.inner, &self.pinned).map(drop))
    }
}

impl<R: Rpc> Rpc for Gate<R> {
    fn call(&self, method: &str, params: Value) -> Result<String, String> {
        self.verdict().clone()?;
        self.inner.call(method, params)
    }
}

/// A fake node for the tests of this module and of the wallet.
#[cfg(test)]
pub(crate) mod testing {
    use super::*;
    use std::sync::Mutex;

    /// Answers `getZoneId` with `zone` (or fails) and anything else with `7`, and records what it was asked.
    pub struct Node {
        pub zone: Result<String, String>,
        asked: Mutex<Vec<String>>,
    }

    impl Node {
        pub fn new(zone: Result<String, String>) -> Self {
            Node {
                zone,
                asked: Mutex::new(Vec::new()),
            }
        }
        pub fn asked(&self, method: &str) -> usize {
            self.asked
                .lock()
                .unwrap()
                .iter()
                .filter(|m| *m == method)
                .count()
        }
    }

    impl Rpc for Node {
        fn call(&self, method: &str, _: Value) -> Result<String, String> {
            self.asked.lock().unwrap().push(method.into());
            match (method, &self.zone) {
                ("getZoneId", Ok(z)) => Ok(format!(r#"{{"jsonrpc":"2.0","id":1,"result":"{z}"}}"#)),
                ("getZoneId", Err(e)) => Err(e.clone()),
                _ => Ok(r#"{"jsonrpc":"2.0","id":1,"result":7}"#.into()),
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::testing::Node;
    use super::*;

    const OTHER: &str = "11111111111111111111111111111111111111111111111111111111111111aa";

    fn zone() -> Pinned {
        parse_zone(ZONE_ID)
    }

    #[test]
    fn the_right_zone_passes_every_call_and_is_asked_once() {
        let g = Gate::new(Node::new(Ok(ZONE_ID.into())), zone());
        assert!(g.call("getLastBlockId", Value::Null).is_ok());
        assert!(g.call("getLastBlockId", Value::Null).is_ok());
        assert_eq!(
            (g.inner.asked("getZoneId"), g.inner.asked("getLastBlockId")),
            (1, 2)
        );
    }

    #[test]
    fn another_zone_refuses_every_call_and_names_both_zones() {
        let g = Gate::new(Node::new(Ok(OTHER.into())), zone());
        let e = g.call("getLastBlockId", Value::Null).unwrap_err();
        assert!(
            e.contains(ZONE_ID) && e.contains(OTHER) && e.contains("LEZ v0.4.1"),
            "{e}"
        );
        assert!(g.call("sendTransaction", Value::Null).is_err());
        assert_eq!(
            g.inner.asked("getLastBlockId") + g.inner.asked("sendTransaction"),
            0
        );
    }

    #[test]
    fn an_unreadable_zone_refuses_the_calls() {
        // A LEZ v0.3 node has no getZoneId; an offline node has no answer at all.
        for why in [
            "rpc error: method not found",
            "getZoneId: connection refused",
        ] {
            let g = Gate::new(Node::new(Err(why.into())), zone());
            let e = g.call("getAccount", Value::Null).unwrap_err();
            assert!(e.contains(why) && e.contains("LEZ v0.4.1"), "{e}");
            assert_eq!(g.inner.asked("getAccount"), 0);
        }
    }

    #[test]
    fn no_program_refuses_without_asking_the_node() {
        let g = Gate::new(Node::new(Ok(ZONE_ID.into())), parse_program(""));
        assert_eq!(
            g.call("getLastBlockId", Value::Null).unwrap_err(),
            NOT_DEPLOYED
        );
        assert_eq!(g.inner.asked("getZoneId"), 0);
    }

    #[test]
    fn ids_parse_or_say_why_not() {
        assert_eq!(parse_program(""), Err(NOT_DEPLOYED.to_string()));
        assert!(parse_program("not base58 !")
            .unwrap_err()
            .contains("PUKAAR_PROGRAM_ID"));
        assert!(parse_program(&bs58::encode([5u8; 31]).into_string()).is_err());
        assert_eq!(
            parse_program(&bs58::encode([5u8; 32]).into_string()),
            Ok([5; 32])
        );
        assert!(parse_zone("abcd").unwrap_err().contains("PUKAAR_ZONE_ID"));
        assert_eq!(hex::encode(zone().unwrap()), ZONE_ID);
    }
}
