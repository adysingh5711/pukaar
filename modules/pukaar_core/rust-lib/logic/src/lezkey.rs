//! The LEZ key and the profile encryption primitives (port-plan "Key handling", "Encryption").
//!
//! LEZ v0.4.1 public account (`lee` `signature/signing_keys.rs`, `schnorr.rs`; the domains are in the
//! rules crate, `lez_key_seed` and `lez_keygen_candidate`):
//! - Account secret: HKDF-SHA256(ikm = Pukaar seed, no salt, info = INFO). The wallet takes it with
//!   `wallet account import public --secret`. It is not a Schnorr key and needs no validity check.
//! - Schnorr key at nonce n: the first `lez_keygen_candidate(lez_key_seed(secret, n), ctr)`, ctr 0..=255,
//!   that is a valid secp256k1 scalar. A transaction is signed with the key at the nonce of its message.
//! - Account id: `AccountId::for_initial_key` of the nonce-0 key, so it never changes when the key rotates.
//! - Signature: BIP340 over a 32-byte message used as is, as LEZ `Signature::new`.
//! - Sealed box: libsodium `crypto_box_seal` to the X25519 form of the Pukaar ed25519 key.

use crypto_box::aead::OsRng;
use ed25519_dalek::{SigningKey, VerifyingKey};
use hkdf::Hkdf;
use k256::schnorr;
use pukaar_communities_rules::{lez_key_seed, lez_keygen_candidate};
use sha2::Sha256;
use zeroize::Zeroizing;

const INFO: &[u8] = b"pukaar/lez-key/v1";

/// The LEZ account secret of a Pukaar seed (the 32-byte ed25519 secret key). Wiped when dropped; it derefs to
/// `&[u8; 32]`.
#[must_use]
pub fn derive_lez_secret(seed: &[u8; 32]) -> Zeroizing<[u8; 32]> {
    let mut out = Zeroizing::new([0u8; 32]);
    Hkdf::<Sha256>::new(None, seed)
        .expand(INFO, &mut *out)
        .expect("32 bytes fit HKDF-SHA256");
    out
}

/// The Schnorr signing key of the account `secret` at `nonce`: the first valid candidate of its key seed.
#[must_use]
pub fn lez_signing_key(secret: &[u8; 32], nonce: u128) -> schnorr::SigningKey {
    let seed = Zeroizing::new(lez_key_seed(secret, nonce));
    (0..=u8::MAX)
        .find_map(|ctr| {
            let candidate = Zeroizing::new(lez_keygen_candidate(&seed, ctr));
            schnorr::SigningKey::from_bytes(&*candidate).ok()
        })
        .expect("one of 256 candidates is a valid scalar")
}

fn x_only(key: &schnorr::SigningKey) -> [u8; 32] {
    key.verifying_key().to_bytes().into()
}

/// The x-only public key (BIP340) of a Schnorr secret key.
#[must_use]
pub fn schnorr_public_key(sk: &[u8; 32]) -> [u8; 32] {
    x_only(&schnorr::SigningKey::from_bytes(sk).expect("a valid Schnorr key"))
}

/// The nonce-0 public key of an account: the key that names it, and that a join request carries.
#[must_use]
pub fn lez_public_key(secret: &[u8; 32]) -> [u8; 32] {
    x_only(&lez_signing_key(secret, 0))
}

/// The key state that LEZ keeps for an x-only Schnorr key: `KeyType::Schnorr` (0) ‖ its commitment.
fn key_state(pk: &[u8; 32]) -> [u8; 33] {
    let mut out = [0u8; 33];
    out[1..].copy_from_slice(&pukaar_communities_rules::lez_key_commitment(pk));
    out
}

/// The initial key of the account (66 hex chars): the key state of its nonce-0 key. Since LEZ v0.4 a sender
/// must name an account that has never received anything by it (`wallet ... --to-initial-key`).
#[must_use]
pub fn lez_initial_key_hex(secret: &[u8; 32]) -> String {
    hex::encode(key_state(&lez_public_key(secret)))
}

/// The public account id; the wallet prints it as `Public/<base58 of these bytes>`.
#[must_use]
pub fn lez_account_id(secret: &[u8; 32]) -> [u8; 32] {
    pukaar_communities_rules::lez_account_id(&lez_public_key(secret))
}

/// BIP340 signature of a 32-byte hash by the nonce-0 key of the account `secret` (a join request), with
/// fresh aux randomness, as LEZ `Signature::new`.
pub fn schnorr_sign(secret: &[u8; 32], hash: &[u8; 32]) -> [u8; 64] {
    let mut aux = [0u8; 32];
    getrandom::getrandom(&mut aux).expect("os rng");
    sign_key_with_aux(&lez_signing_key(secret, 0), hash, &aux)
}

fn sign_key_with_aux(key: &schnorr::SigningKey, hash: &[u8; 32], aux: &[u8; 32]) -> [u8; 64] {
    key.sign_prehash_with_aux_rand(hash, aux)
        .expect("BIP340 signing")
        .to_bytes()
}

/// The X25519 public key of a Pukaar key (libsodium `crypto_sign_ed25519_pk_to_curve25519`).
pub fn x25519_public(key: &VerifyingKey) -> [u8; 32] {
    key.to_montgomery().to_bytes()
}

/// The X25519 secret: the clamped first half of SHA-512(seed), as libsodium
/// `crypto_sign_ed25519_sk_to_curve25519` (crypto_box clamps the bytes).
fn x25519_secret(key: &SigningKey) -> crypto_box::SecretKey {
    crypto_box::SecretKey::from_bytes(key.to_scalar_bytes())
}

/// Sealed box (ephemeral X25519, XSalsa20-Poly1305, nonce = BLAKE2b(epk ‖ pk)): 48 bytes longer.
pub fn seal(recipient_x25519: &[u8; 32], plaintext: &[u8]) -> Vec<u8> {
    crypto_box::PublicKey::from_bytes(*recipient_x25519)
        .seal(&mut OsRng, plaintext)
        .expect("seal")
}

/// Open a sealed box with the Pukaar key of the recipient; `None` for a wrong key or a bad box.
pub fn open(recipient: &SigningKey, sealed: &[u8]) -> Option<Vec<u8>> {
    x25519_secret(recipient).unseal(sealed).ok()
}

#[cfg(test)]
mod tests {
    use super::*;
    use chacha20poly1305::aead::{Aead, KeyInit};
    use chacha20poly1305::{XChaCha20Poly1305, XNonce};
    use k256::schnorr::signature::hazmat::PrehashVerifier;
    use sha2::Digest;

    fn h<const N: usize>(s: &str) -> [u8; N] {
        hex::decode(s).unwrap().try_into().unwrap()
    }

    // Fixed TEST seed 00 01 .. 1f, never a real key. The secret is HKDF-SHA256 (Python stdlib HMAC by hand).
    const SEED: &str = "000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f";
    const LEZ_SECRET: &str = "6f4cd00b05182f2061911d286ea71b947d880c0f3ed793456962b40316394f23";
    // `wallet account import public --secret` of LEZ v0.4.1 (examples/program_deployment/README.md), and the
    // account that the live testnet (zone 52a0e231...) holds for it. That account is at nonce 3, so the
    // signature program's actor state `[KeyType::Schnorr, key commitment]` is the commitment of the key at nonce 3.
    const WALLET_SECRET: &str = "10a26a9aec7d34b82364eeae45c5294dbb0a764b000b94eeb9b58511dc487c4d";
    const WALLET_ACCOUNT_B58: &str = "7VDm7YRPvimbZgCzuFqCGf6RwPsTV3XY5W9DzT71oain";
    const WALLET_KEY_STATE: &str =
        "00f7f996a330f6c7f7ab427ad7ef7f5f2c503b3336acdc2462d4290a91841aa868";

    #[test]
    fn the_secret_is_the_hkdf_output_and_is_not_a_schnorr_key() {
        assert_eq!(hex::encode(derive_lez_secret(&h(SEED))), LEZ_SECRET);
        // Any 32 bytes are an account secret. The Schnorr key is derived from it per nonce, so it differs.
        let secret = derive_lez_secret(&h(SEED));
        assert_ne!(lez_signing_key(&secret, 0).to_bytes().as_slice(), *secret);
    }

    #[test]
    fn account_id_and_keys_match_lez_v0_4_1() {
        // Known answers of `signing_keys.rs` / `schnorr.rs` for the secret [7; 32] (also in the rules crate).
        let pk0 = lez_public_key(&[7; 32]);
        assert_eq!(
            hex::encode(pk0),
            "c633dbb2522dd340094b469d8a4b2acb067731140e2e4880978269116aa05d8c"
        );
        assert_eq!(
            hex::encode(lez_account_id(&[7; 32])),
            "a3b531a5663f74825b2aade813c53fe1c042a1a7c1512e1966f4bdb43e31aa7b"
        );
        // Wallet and testnet: the id, and the commitment that the chain stores for the account.
        let wallet = h::<32>(WALLET_SECRET);
        assert_eq!(
            bs58::encode(lez_account_id(&wallet)).into_string(),
            WALLET_ACCOUNT_B58
        );
        let pk3 = x_only(&lez_signing_key(&wallet, 3));
        assert_eq!(
            hex::encode(key_state(&pk3)),
            WALLET_KEY_STATE,
            "the key at nonce 3 is the one the chain holds"
        );
    }

    #[test]
    fn the_initial_key_is_the_key_type_and_the_commitment_of_the_nonce_0_key() {
        // Python: "00" + sha256(b"/LEE/v0.3/KeyCommitment/Schnorr/" + pk0 of [7; 32]).hexdigest()
        assert_eq!(
            lez_initial_key_hex(&[7; 32]),
            "000a0588525aa0471d8e1d76e883b30a5f1446cb16e3005ab3f6380b94f14165ff"
        );
    }

    #[test]
    fn the_signing_key_changes_with_the_nonce_and_the_id_does_not() {
        let secret = [7u8; 32];
        let key = |n| lez_signing_key(&secret, n).to_bytes();
        assert_ne!(key(0), key(1));
        assert_eq!(
            key(1),
            lez_signing_key(&secret, 1).to_bytes(),
            "deterministic"
        );
        // The nonce-1 key is the first valid candidate of the nonce-1 seed.
        let seed = pukaar_communities_rules::lez_key_seed(&secret, 1);
        assert_eq!(
            key(1).as_slice(),
            pukaar_communities_rules::lez_keygen_candidate(&seed, 0),
            "a valid first candidate"
        );
        assert_eq!(
            lez_account_id(&secret),
            pukaar_communities_rules::lez_account_id(&lez_public_key(&secret))
        );
    }

    #[test]
    fn bip340_vectors_sign_and_verify() {
        // bitcoin/bips bip-0340/test-vectors.csv rows 0..=2 (also in LEZ bip340_test_vectors.rs).
        let rows = [
            ("0000000000000000000000000000000000000000000000000000000000000003",
             "F9308A019258C31049344F85F89D5229B531C845836F99B08601F113BCE036F9",
             "0000000000000000000000000000000000000000000000000000000000000000",
             "0000000000000000000000000000000000000000000000000000000000000000",
             "E907831F80848D1069A5371B402410364BDF1C5F8307B0084C55F1CE2DCA821525F66A4A85EA8B71E482A74F382D2CE5EBEEE8FDB2172F477DF4900D310536C0"),
            ("B7E151628AED2A6ABF7158809CF4F3C762E7160F38B4DA56A784D9045190CFEF",
             "DFF1D77F2A671C5F36183726DB2341BE58FEAE1DA2DECED843240F7B502BA659",
             "0000000000000000000000000000000000000000000000000000000000000001",
             "243F6A8885A308D313198A2E03707344A4093822299F31D0082EFA98EC4E6C89",
             "6896BD60EEAE296DB48A229FF71DFE071BDE413E6D43F917DC8DCF8C78DE33418906D11AC976ABCCB20B091292BFF4EA897EFCB639EA871CFA95F6DE339E4B0A"),
            ("C90FDAA22168C234C4C6628B80DC1CD129024E088A67CC74020BBEA63B14E5C9",
             "DD308AFEC5777E13121FA72B9CC1B7CC0139715309B086C960E18FD969774EB8",
             "C87AA53824B4D7AE2EB035A2B5BBBCCC080E76CDC6D1692C4B0B62D798E6D906",
             "7E2D58D8B3BCDF1ABADEC7829054F90DDA9805AAB56C77333024B9D0A508B75C",
             "5831AAEED7B44BB74E5EAB94BA9D4294C49BCF2A60728D8B4C200F50DD313C1BAB745879A5AD954A72C45A91C3A51D3C7ADEA98D82F8481E0E1E03674A6F3FB7"),
        ];
        for (sk, pk, aux, msg, sig) in rows {
            let (sk, pk) = (h::<32>(sk), h::<32>(pk));
            assert_eq!(schnorr_public_key(&sk), pk);
            let key = schnorr::SigningKey::from_bytes(&sk).unwrap();
            assert_eq!(sign_key_with_aux(&key, &h(msg), &h(aux)), h::<64>(sig));
        }
    }

    #[test]
    fn signature_verifies_as_lez_does() {
        // LEZ `Signature::is_valid_for`: VerifyingKey::from_bytes(x-only) + verify_prehash.
        let secret = derive_lez_secret(&h(SEED));
        let msg = Sha256::digest(b"join request").into();
        let sig = schnorr_sign(&secret, &msg);
        let vk = schnorr::VerifyingKey::from_bytes(&lez_public_key(&secret)).unwrap();
        let ok = |m: &[u8; 32], s: &[u8; 64]| {
            vk.verify_prehash(m, &schnorr::Signature::try_from(&s[..]).unwrap())
                .is_ok()
        };
        assert!(ok(&msg, &sig));
        assert!(!ok(&[0; 32], &sig));
        assert_ne!(
            sig,
            schnorr_sign(&secret, &msg),
            "aux randomness must be fresh"
        );
    }

    #[test]
    fn x25519_keys_match_libsodium() {
        // From libsodium crypto_sign_seed_keypair + crypto_sign_ed25519_{pk,sk}_to_curve25519.
        let key = SigningKey::from_bytes(&h(SEED));
        assert_eq!(
            hex::encode(key.verifying_key().to_bytes()),
            "03a107bff3ce10be1d70dd18e74bc09967e4d6309ba50d5f1ddc8664125531b8"
        );
        let xpk = x25519_public(&key.verifying_key());
        assert_eq!(
            hex::encode(xpk),
            "4701d08488451f545a409fb58ae3e58581ca40ac3f7f114698cd71deac73ca01"
        );
        // crypto_box keeps the unclamped bytes; libsodium returns them clamped.
        let mut xsk = x25519_secret(&key).to_bytes();
        (xsk[0], xsk[31]) = (xsk[0] & 248, xsk[31] & 127 | 64);
        assert_eq!(
            hex::encode(xsk),
            "3894eea49c580aef816935762be049559d6d1440dede12e6a125f1841fff8e6f"
        );
        assert_eq!(x25519_secret(&key).public_key().to_bytes(), xpk);
    }

    #[test]
    fn sealed_box_round_trip_wrong_key_and_libsodium() {
        let key = SigningKey::from_bytes(&h(SEED));
        let community_key = [7u8; 32];
        let sealed = seal(&x25519_public(&key.verifying_key()), &community_key);
        assert_eq!(sealed.len(), 32 + 48);
        assert_eq!(open(&key, &sealed).unwrap(), community_key);
        assert!(open(&SigningKey::from_bytes(&[9; 32]), &sealed).is_none());
        let mut bad = sealed.clone();
        bad[40] ^= 1;
        assert!(open(&key, &bad).is_none());
        // Sealed by libsodium crypto_box_seal to the same X25519 key.
        let libsodium: Vec<u8> = hex::decode("161d63134e54c5328f6bb9561fa6a89922458c0b2198ee2def46aa18bc8c921a5a853da85cc277b27836c07ca1d226281eff1094b39441e69a57653ea98e80ee9500972ae932b756b4e2d481ecef8ef1").unwrap();
        assert_eq!(open(&key, &libsodium).unwrap(), community_key);
    }

    #[test]
    fn xchacha_profile_body_matches_libsodium() {
        // libsodium crypto_aead_xchacha20poly1305_ietf_encrypt, key 01*32, nonce 02*24, no AD.
        let body = br#"{"display_name":"Asha","bio":"nurse"}"#;
        let c = XChaCha20Poly1305::new(&[1u8; 32].into());
        let n = XNonce::from_slice(&[2u8; 24]);
        let ct = c.encrypt(n, &body[..]).unwrap();
        assert_eq!(hex::encode(&ct), "b7445286d907902cd93e0ff01f355ba4ef9482c054c40735220ed34c4bf391ede20ba0f31b6ad5c377535bbbc08d1037b841ee1749");
        assert_eq!(c.decrypt(n, &ct[..]).unwrap(), body);
    }
}
