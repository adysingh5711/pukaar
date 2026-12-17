//! Read-only checks against the real testnet. Run them with `cargo test --features http -- --ignored`.
//! They send no transaction.
#![cfg(feature = "http")]
use pukaar_logic::chain::{b58, shard_of, AccountId};
use pukaar_logic::lezkey::{derive_lez_secret, lez_account_id};
use pukaar_logic::reducer::Rank;
use pukaar_logic::rpc::{
    check_zone, claim_ms, clock_ms, refresh, zone_id, Chain, HttpRpc, Rpc, CLAIM_MARGIN_MS,
};
use serde_json::json;

const RPC_URL: &str = "https://testnet.lez.logos.co";
/// The zone of the LEZ v0.4.1 testnet (`getZoneId`). A reset gives a new one: the app must refuse to send.
const ZONE_V0_4_1_TESTNET: &str =
    "52a0e23142834d7fd34215a14622015982d3c0b2e5c0252a74addf9bb6671bcb";
/// NEEDS THE V0.4.1 DEPLOY: the account id (base58) of the deployed `pukaar_communities` program on the v0.4.1 testnet.
/// Empty until then; the roster test below fails with a message while it is.
const NEEDS_DEPLOY_PROGRAM_ID_B58: &str = "";
/// NEEDS THE V0.4.1 DEPLOY: the id (64 hex) of the test community that `create_community` made there, whose members are the
/// test users 1 (super admin), 2 (admin) and 3 (removed), `roster_len` 4.
const NEEDS_DEPLOY_COMMUNITY_ID_HEX: &str = "";

fn rpc() -> HttpRpc {
    HttpRpc::new(RPC_URL)
}

#[test]
#[ignore = "reads https://testnet.lez.logos.co"]
fn the_zone_the_clock_and_the_account_shape_are_those_of_lez_v0_4_1() {
    let rpc = rpc();
    let pinned: [u8; 32] = hex::decode(ZONE_V0_4_1_TESTNET)
        .unwrap()
        .try_into()
        .unwrap();
    assert_eq!(zone_id(&rpc), Ok(pinned));
    assert_eq!(check_zone(&rpc, &pinned), Ok(()));
    assert!(check_zone(&rpc, &[1; 32]).is_err());
    // The clock account is readable over RPC, in the clock program's actor state.
    let clock = clock_ms(&rpc).unwrap();
    assert!(clock > 1_700_000_000_000, "a time in ms: {clock}");
    let claim = claim_ms(&rpc).unwrap();
    assert!(
        claim + CLAIM_MARGIN_MS >= clock && claim + CLAIM_MARGIN_MS <= clock_ms(&rpc).unwrap(),
        "the clock only goes forward"
    );
    // An account the chain never wrote answers null; a written one answers `actor_states`, never `shards`.
    let unknown = rpc.call("getAccount", json!([b58(&[0xAB; 32])])).unwrap();
    assert_eq!(shard_of(&unknown, &[0; 32]), Ok(vec![]));
    let genesis = lez_account_id(
        &hex::decode("10a26a9aec7d34b82364eeae45c5294dbb0a764b000b94eeb9b58511dc487c4d")
            .unwrap()
            .try_into()
            .unwrap(),
    );
    let text = rpc.call("getAccount", json!([b58(&genesis)])).unwrap();
    assert!(
        text.contains("actor_states") && !text.contains("shards"),
        "{text}"
    );
    assert_eq!(
        shard_of(&text, &[0; 32]),
        Ok(vec![]),
        "no native balance record at an unfunded account"
    );
}

#[test]
#[ignore = "needs the v0.4.1 deploy of pukaar_communities: set NEEDS_DEPLOY_* above"]
fn the_real_testnet_community_has_the_expected_roles() {
    assert!(
        !NEEDS_DEPLOY_PROGRAM_ID_B58.is_empty() && !NEEDS_DEPLOY_COMMUNITY_ID_HEX.is_empty(),
        "deploy pukaar_communities on the LEZ v0.4.1 testnet, make the test community, and set NEEDS_DEPLOY_* in this file"
    );
    let program: AccountId = bs58::decode(NEEDS_DEPLOY_PROGRAM_ID_B58)
        .into_vec()
        .unwrap()
        .try_into()
        .unwrap();
    let community: [u8; 32] = hex::decode(NEEDS_DEPLOY_COMMUNITY_ID_HEX)
        .unwrap()
        .try_into()
        .unwrap();
    let acct = |n: u8| lez_account_id(&derive_lez_secret(&[n; 32]));
    let key = |n: u8| {
        ed25519_dalek::SigningKey::from_bytes(&[n; 32])
            .verifying_key()
            .to_bytes()
    };
    let c = Chain::shared(program, community, acct(1));
    for n in [2, 3] {
        c.lock().unwrap().track(acct(n));
    }
    refresh(&c, &rpc());
    let c = c.lock().unwrap();
    assert!(c.ok, "read failed: {:?}", c.error);
    assert!(c.block > 0);
    assert_eq!(c.role_at(&key(1), u64::MAX), Some(Rank::SuperAdmin));
    assert_eq!(c.role_at(&key(2), u64::MAX), Some(Rank::Admin));
    assert_eq!(c.role_at(&key(3), u64::MAX), None, "t3 was removed");
    assert_eq!(c.status_json()["roster_len"], 4);
}
