//! The checks and the entries of the module methods, against the fake world of the queue tests.

use super::*;
use crate::event::Body;
use crate::event::Key;
use crate::fetch::{Details, Places, DETAILS_SCHEMA};
use crate::node::Node;
use crate::profile::{About, Announce};
use crate::queue::tests::{acct, joiner, joiner_with, key, pk, World, PROGRAM, T0};
use crate::reducer::Config;
use crate::rpc::{refresh, Chain, SharedChain};
use crate::sync::Wire;
use pukaar_communities_rules::MemberStatus;
use pukaar_communities_rules::{check_join_request, Role};

const NOW: u64 = T0;

/// The node of member `n` on the community of the world, with the chain read.
fn node(w: &World, n: u8) -> Node {
    for u in [2, 3, 4] {
        w.chain.lock().unwrap().track(acct(u));
    }
    refresh(&w.chain, &*w.rpc);
    let mut nd = Node::join(key(n), w.community_id());
    nd.attach_chain(w.chain.clone());
    nd.attach_fetched(w.fetched.clone());
    nd.config = Config {
        categories: vec!["water".into()],
        max_open_per_author: 5,
        ..Default::default()
    };
    nd.locations = vec![Location {
        code: "W-01".into(),
        label: "Tap".into(),
        group: "Water".into(),
    }];
    nd
}

fn hexk(n: u8) -> String {
    hex::encode(pk(n))
}

fn locked(w: &World) -> std::sync::MutexGuard<'_, Queue> {
    w.q.lock().unwrap()
}

#[test]
fn a_role_change_is_held_until_send_batch() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Resident));
    let n = node(&w, 1);
    let mut q = locked(&w);
    let id = grant(&n, &mut q, &hexk(2), "steward", "Ravi", NOW).unwrap();
    let e = q.entries.iter().find(|e| e.id == id).unwrap();
    assert_eq!(e.state, St::Held);
    assert_eq!(
        e.intent,
        Intent::SetRole {
            items: vec![(acct(2), writes::role_code(Role::Steward))]
        }
    );
    assert_eq!(
        grant(&n, &mut q, &hexk(2), "resident", "", NOW).unwrap_err(),
        "they have this role already"
    );
    assert!(grant(&n, &mut q, &hexk(2), "boss", "", NOW)
        .unwrap_err()
        .contains("unknown role"));
    assert!(grant(&n, &mut q, "zz", "steward", "x", NOW).is_err());
    // A newer choice for the same person replaces the held one.
    let id2 = grant(&n, &mut q, &hexk(2), "admin", "Ravi", NOW).unwrap();
    let held: Vec<u64> = q.held(&w.community_id()).map(|e| e.id).collect();
    assert_eq!(held, vec![id2]);
    // Nothing was sent. The signed name of the new staff member (O5) is the only entry that is not held,
    // and the second choice replaced the first.
    let names: Vec<_> = q
        .entries
        .iter()
        .filter(|e| e.state != St::Held)
        .map(|e| e.intent.name())
        .collect();
    assert_eq!(names, vec!["staff_name"]);
}

#[test]
fn only_an_admin_may_grant_and_the_rules_are_checked_first() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Resident));
    w.put_member(&w.member(3, Role::Steward));
    let mut q = locked(&w);
    // A resident cannot.
    let resident = node(&w, 2);
    assert!(grant(&resident, &mut q, &hexk(3), "resident", "", NOW)
        .unwrap_err()
        .starts_with("not allowed"));
    assert!(revoke(&resident, &mut q, &hexk(3), "spam", NOW)
        .unwrap_err()
        .starts_with("not allowed"));
    assert!(send_batch(&resident, &mut q, NOW)
        .unwrap_err()
        .starts_with("not allowed"));
    assert!(place_edit(
        &resident,
        &mut q,
        Place::Add {
            code: "B-01",
            label: "Bin",
            group: "Bins"
        },
        NOW
    )
    .unwrap_err()
    .starts_with("not allowed"));
    // A stranger has no role at all.
    let stranger = node(&w, 9);
    assert!(grant(&stranger, &mut q, &hexk(3), "resident", "", NOW)
        .unwrap_err()
        .contains("not an approved member"));
    assert!(q.entries.is_empty(), "nothing queued by a refused request");
}

#[test]
fn an_approval_needs_the_request_and_the_profile() {
    let w = World::new();
    let n = node(&w, 1);
    let community = w.community_id();
    let mut q = locked(&w);
    assert!(grant(&n, &mut q, &hexk(4), "resident", "", NOW)
        .unwrap_err()
        .contains("no join request"));
    let req = crate::joinreq::build(
        &key(4),
        &crate::lezkey::derive_lez_secret(&[4; 32]),
        community,
        NOW,
        NOW + REQUEST_VALID_MS,
    );
    assert!(q.keep_request(&community, &req, NOW));
    assert!(grant(&n, &mut q, &hexk(4), "resident", "", NOW)
        .unwrap_err()
        .contains("profile has not arrived"));
    // The announce comes (the joiner helper makes one).
    drop(q);
    let _ = joiner(&w, 4, 0);
    let mut q = locked(&w);
    assert!(grant(&n, &mut q, &hexk(4), "steward", " ", NOW)
        .unwrap_err()
        .contains("needs a name"));
    let rows = pending_rows(&n, &q, NOW);
    assert_eq!(
        (
            rows.len(),
            rows[0]["queued"].clone(),
            rows[0]["key"].clone()
        ),
        (1, false.into(), hexk(4).into())
    );
    let id = grant(&n, &mut q, &hexk(4), "resident", "", NOW).unwrap();
    let e = q.entries.iter().find(|e| e.id == id).unwrap();
    let Intent::Approve { items, .. } = &e.intent else {
        panic!()
    };
    assert_eq!((e.state, items[0].request.as_slice()), (St::Held, &req[..]));
    assert_eq!(pending_rows(&n, &q, NOW)[0]["queued"], true);
    // A double click replaces, it does not stack.
    grant(&n, &mut q, &hexk(4), "resident", "", NOW).unwrap();
    assert_eq!(q.held(&community).count(), 1);
    // Each row says when the request stops being valid, and the time left.
    let row = &pending_rows(&n, &q, NOW + 3_600_000)[0];
    assert_eq!(
        (row["valid_until"].as_u64(), row["left"].as_str()),
        (Some((NOW + REQUEST_VALID_MS) / 1000), Some("23 h"))
    );
    // The request expires: it is gone from the list and cannot be granted.
    assert!(pending_rows(&n, &q, NOW + REQUEST_VALID_MS + 1).is_empty());
}

#[test]
fn the_time_left_of_a_request_is_in_plain_words() {
    let h = 3_600_000;
    let cases = [
        (0, ""),
        (999, ""),
        (1_000, "1 min"),
        (61_000, "2 min"),
        (59 * 60_000, "59 min"),
        (h, "1 h"),
        (23 * h + 59 * 60_000, "23 h"),
        (47 * h, "47 h"),
        (48 * h, "2 d"),
        (REQUEST_VALID_MS, "24 h"),
    ];
    for (left, want) in cases {
        assert_eq!(left_text(5_000 + left, 5_000), want, "{left} ms left");
    }
    assert_eq!(left_text(1_000, 5_000), "", "past");
}

#[test]
fn my_identity_says_requested_then_expired_then_requested_again() {
    let w = World::new();
    let mut q = locked(&w);
    let n = node(&w, 2);
    assert_eq!(my_pending(&n, &q, NOW), None, "no request sent");
    let until = NOW + REQUEST_VALID_MS;
    join(&n, &mut q, NOW);
    assert_eq!(my_pending(&n, &q, NOW), Some(("requested", Some(until))));
    assert_eq!(
        my_pending(&n, &q, until - 1),
        Some(("requested", Some(until))),
        "valid to the last ms"
    );
    // Past `valid_until` the request is expired: the UI says so and offers to send it again.
    assert_eq!(
        my_pending(&n, &q, until + 1),
        Some(("expired", Some(until)))
    );
    // Send again: a new request with a new day.
    join_again(&n, &mut q, until + 1).unwrap();
    assert_eq!(
        my_pending(&n, &q, until + 1),
        Some(("requested", Some(until + 1 + REQUEST_VALID_MS)))
    );
    // A decline wins over nothing: no request, declined.
    (q.mine, q.declined) = (None, true);
    assert_eq!(my_pending(&n, &q, until + 1), Some(("declined", None)));
}

#[test]
fn an_approval_waits_for_the_profile_bytes_and_queues_nothing_before() {
    let w = World::new();
    let n = node(&w, 1);
    let community = w.community_id();
    // The announce is here, the file is not (Delivery brought only the pointer).
    let req = joiner_with(&w, 4, 0, false);
    let mut q = locked(&w);
    assert!(q.keep_request(&community, &req.request, NOW));
    assert_eq!(
        grant(&n, &mut q, &hexk(4), "resident", "", NOW).unwrap_err(),
        "This person's profile has not arrived yet. Try again in a minute."
    );
    assert!(
        q.entries.is_empty(),
        "nothing is queued, so nothing waits in the write thread"
    );
    // The file comes in a ProfileBlob message: the same click now works.
    let a = w.fetched.lock().unwrap().announce_of(&pk(4)).unwrap();
    let msg = Wire::ProfileBlob {
        announce: a.clone(),
        file: w.store.get(&a.cid),
    }
    .encode();
    let Some(Wire::ProfileBlob { announce, file }) = Wire::decode(&msg) else {
        panic!()
    };
    assert!(n.on_profile_blob(announce, file));
    grant(&n, &mut q, &hexk(4), "resident", "", NOW).unwrap();
    assert_eq!(q.held(&community).count(), 1);
}

#[test]
fn a_join_and_an_inline_profile_reach_an_admin_who_approves_with_no_download() {
    use pukaar_communities_rules::Instruction;
    let w = World::new();
    let n = node(&w, 1);
    let community = w.community_id();
    // The joiner (key 4) sends a signed request and its profile file. Its Storage CID is in no store.
    let request = joinreq::build(
        &key(4),
        &derive_lez_secret(&[4; 32]),
        community,
        NOW,
        NOW + REQUEST_VALID_MS,
    )
    .to_vec();
    let body = profile::Body {
        display_name: "Ravi".into(),
        bio: "nurse".into(),
        experience: "10 years".into(),
        ..Default::default()
    };
    let file = profile::build(&key(4), &community, &acct(4), 1, 1, &body, None, &[pk(1)]).unwrap();
    let bytes = profile::to_bytes(&file);
    let announce = Announce::sign(
        &key(4),
        community,
        1,
        "zNotInAnyStore",
        crate::event::sha256(&bytes),
    );
    let wire = [
        Wire::JoinReq(request.clone()).encode(),
        Wire::ProfileBlob {
            announce,
            file: bytes,
        }
        .encode(),
    ];
    // The admin node handles them as the module does.
    for m in &wire {
        match Wire::decode(m) {
            Some(Wire::JoinReq(r)) => {
                n.on_join_req(&r);
                assert!(locked(&w).keep_request(&community, &r, NOW));
            }
            Some(Wire::ProfileBlob { announce, file }) => {
                assert!(n.on_profile_blob(announce, file))
            }
            _ => panic!("unexpected message"),
        }
    }
    // The fetcher runs once with a working Storage (it reads the keyring of the admin's own node). Then
    // every download fails: no remote node can be reached.
    crate::fetch::fetch_cycle(&*w.store, &w.chain, &w.fetched, &w.key);
    w.store
        .no_download
        .store(true, std::sync::atomic::Ordering::Relaxed);

    let mut q = locked(&w);
    grant(&n, &mut q, &hexk(4), "resident", "", NOW).unwrap();
    assert_eq!(send_batch(&n, &mut q, NOW).unwrap().len(), 1);
    drop(q);
    w.tick(T0);
    let e = w.q.lock().unwrap().entries[0].clone();
    assert_eq!((e.state, e.reason), (St::Queued, None));
    assert_eq!(
        w.store.refused.load(std::sync::atomic::Ordering::Relaxed),
        0,
        "no download was tried"
    );
    let Intent::Approve { items, .. } = &e.intent else {
        panic!()
    };
    let p = items[0].profile.clone().unwrap();
    // The file in Storage has the community wrap and the joiner opens it with the new keyring.
    let ring = profile::keyring_from_bytes(&e.blobs[0].bytes).unwrap();
    let keys = profile::open_keyring(&ring, &key(4)).unwrap();
    let out = profile::from_bytes(&w.store.get(&p.cid)).unwrap();
    assert_eq!(
        profile::open(&out, &key(4), &keys).unwrap().display_name,
        "Ravi"
    );
    // The approval instruction is built.
    w.tick(T0 + 1);
    let Instruction::ApproveBatch(ix) = crate::queue::tests::decode(&w.sent()[0]) else {
        panic!("not approve_batch")
    };
    assert_eq!(
        (ix.items.len(), ix.items[0].item.profile_cid.as_str()),
        (1, p.cid.as_str())
    );
    assert_eq!(
        w.store.refused.load(std::sync::atomic::Ordering::Relaxed),
        0
    );
}

#[test]
fn a_revoke_needs_a_reason_and_never_hits_a_super_admin() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Resident));
    let n = node(&w, 1);
    let mut q = locked(&w);
    assert!(revoke(&n, &mut q, &hexk(2), "  ", NOW)
        .unwrap_err()
        .contains("reason"));
    assert!(revoke(&n, &mut q, &hexk(2), &"x".repeat(501), NOW)
        .unwrap_err()
        .contains("too long"));
    assert!(
        revoke(&n, &mut q, &hexk(1), "bye", NOW)
            .unwrap_err()
            .starts_with("not allowed"),
        "a super admin cannot be revoked"
    );
    assert!(revoke(&n, &mut q, &hexk(7), "bye", NOW)
        .unwrap_err()
        .contains("not an active member"));
    let id = revoke(&n, &mut q, &hexk(2), " spam ", NOW).unwrap();
    let e = q.entries.iter().find(|e| e.id == id).unwrap();
    assert_eq!(
        e.intent,
        Intent::Revoke {
            items: vec![RevokeReq {
                user: acct(2),
                key: pk(2),
                reason: "spam".into()
            }]
        }
    );
    assert_eq!(e.state, St::Held);
}

#[test]
fn super_admin_changes_are_checked_against_the_rules() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Admin));
    w.put_member(&w.member(3, Role::Resident));
    let n = node(&w, 1);
    let mut q = locked(&w);
    let id = super_admin(&n, &mut q, &hexk(2), SuperKind::Add, NOW).unwrap();
    let e = q.entries.iter().find(|e| e.id == id).unwrap();
    assert_eq!(
        (e.state, &e.intent),
        (St::Queued, &Intent::SuperAdd(acct(2)))
    );
    assert_eq!(
        super_admin(&n, &mut q, &hexk(2), SuperKind::Transfer, NOW).map(|_| ()),
        Ok(())
    );
    assert!(
        super_admin(&n, &mut q, &hexk(2), SuperKind::Remove, NOW)
            .unwrap_err()
            .starts_with("not allowed"),
        "2 is not a super admin"
    );
    assert!(super_admin(&n, &mut q, &hexk(1), SuperKind::Remove, NOW)
        .unwrap_err()
        .contains("yourself"));
    assert!(
        super_admin(&n, &mut q, &hexk(1), SuperKind::Transfer, NOW)
            .unwrap_err()
            .starts_with("not allowed"),
        "not to a super admin"
    );
    // An admin who is no super admin cannot.
    let admin = node(&w, 2);
    assert!(super_admin(&admin, &mut q, &hexk(3), SuperKind::Add, NOW)
        .unwrap_err()
        .starts_with("not allowed"));
    // With two super admins on the chain, a third is refused.
    let mut s = w.community.clone();
    s.super_admins[1] = Some(acct(2));
    w.put_community(&s);
    let n = node(&w, 1);
    refresh(&w.chain, &*w.rpc);
    assert!(super_admin(&n, &mut q, &hexk(3), SuperKind::Add, NOW)
        .unwrap_err()
        .contains("two super admins"));
    // With a second super admin, we may remove it, not ourselves.
    assert!(super_admin(&n, &mut q, &hexk(2), SuperKind::Remove, NOW).is_ok());
}

#[test]
fn place_edits_are_checked_on_the_places_that_we_know() {
    let w = World::new();
    let mut n = node(&w, 1);
    // One open report at W-01 (our own event, accepted because we have a role).
    n.publish(
        Body::Report {
            category: "water".into(),
            location: "W-01".into(),
            landmark: String::new(),
            text: "leak".into(),
        },
        10,
    )
    .unwrap();
    let mut q = locked(&w);
    assert!(place_edit(
        &n,
        &mut q,
        Place::Add {
            code: "W-01",
            label: "x",
            group: "y"
        },
        NOW
    )
    .unwrap_err()
    .contains("used already"));
    assert!(place_edit(
        &n,
        &mut q,
        Place::Add {
            code: "",
            label: "x",
            group: "y"
        },
        NOW
    )
    .is_err());
    assert!(place_edit(
        &n,
        &mut q,
        Place::Retire {
            code: "W-01",
            reason: "gone"
        },
        NOW
    )
    .unwrap_err()
    .contains("1 open issue"));
    assert!(place_edit(
        &n,
        &mut q,
        Place::Remove {
            code: "W-01",
            reason: "gone"
        },
        NOW
    )
    .unwrap_err()
    .contains("has had reports"));
    assert!(place_edit(
        &n,
        &mut q,
        Place::Retire {
            code: "W-02",
            reason: "gone"
        },
        NOW
    )
    .unwrap_err()
    .contains("no active location"));
    assert!(place_edit(
        &n,
        &mut q,
        Place::Retire {
            code: "W-01",
            reason: " "
        },
        NOW
    )
    .unwrap_err()
    .contains("reason"));
    assert!(place_edit(
        &n,
        &mut q,
        Place::Edit {
            code: "W-09",
            label: "x",
            group: "y"
        },
        NOW
    )
    .is_err());
    assert!(q.entries.is_empty());
    let id = place_edit(
        &n,
        &mut q,
        Place::Add {
            code: " B-01 ",
            label: "Bin",
            group: "Bins",
        },
        NOW,
    )
    .unwrap();
    let e = q.entries.iter().find(|e| e.id == id).unwrap();
    assert_eq!(e.state, St::Preparing);
    let Intent::Places { ops } = &e.intent else {
        panic!()
    };
    assert_eq!(
        ops,
        &vec![PlaceOp::Add(Location {
            code: "B-01".into(),
            label: "Bin".into(),
            group: "Bins".into()
        })]
    );
    assert!(place_edit(
        &n,
        &mut q,
        Place::Restore {
            code: "W-01",
            reason: "back"
        },
        NOW
    )
    .is_ok());
}

#[test]
fn send_batch_takes_the_held_writes_and_the_member_refreshes() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Resident));
    let n = node(&w, 1);
    let mut q = locked(&w);
    assert_eq!(
        send_batch(&n, &mut q, NOW).unwrap_err(),
        "nothing waits for a batch"
    );
    // Member 2 announces a profile (version 2) that the chain does not hold.
    let body = profile::Body {
        display_name: "Ravi".into(),
        ..Default::default()
    };
    let file = profile::build(
        &key(2),
        &w.community_id(),
        &acct(2),
        2,
        1,
        &body,
        None,
        &[pk(1)],
    )
    .unwrap();
    let bytes = profile::to_bytes(&file);
    let cid = w.store.put(&bytes);
    assert!(w.fetched.lock().unwrap().note_announce(Announce::sign(
        &key(2),
        w.community_id(),
        2,
        &cid,
        crate::event::sha256(&bytes)
    )));
    assert_eq!(status(&n, &q, NOW)["refresh_waiting"], 1);
    grant(&n, &mut q, &hexk(2), "steward", "Ravi", NOW).unwrap();
    let ids = send_batch(&n, &mut q, NOW).unwrap();
    let names: Vec<_> = ids
        .iter()
        .map(|i| q.entries.iter().find(|e| e.id == *i).unwrap().intent.name())
        .collect();
    assert_eq!(names, vec!["set_role", "set_profile"]);
    let p = q.entries.iter().find_map(|e| match &e.intent {
        Intent::SetProfile { items } => Some(items[0].clone()),
        _ => None,
    });
    let p = p.unwrap();
    assert_eq!((p.user, p.prof.cid, p.prof.version), (acct(2), cid, 2));
    // Asked again: the refresh is on its way, nothing new.
    assert_eq!(
        send_batch(&n, &mut q, NOW).unwrap_err(),
        "nothing waits for a batch"
    );
    assert_eq!(status(&n, &q, NOW)["refresh_waiting"], 0);
}

#[test]
fn profile_versions_only_grow() {
    let w = World::new();
    let n = node(&w, 1);
    let mut q = locked(&w);
    let v = |q: &Queue, id: u64| match &q.entries.iter().find(|e| e.id == id).unwrap().intent {
        Intent::Publish { name, version, .. } => (name.clone(), *version),
        _ => panic!(),
    };
    let a = set_profile(&n, &mut q, " Asha\u{7} ", &About::default(), NOW).unwrap();
    let b = set_profile(&n, &mut q, "Asha K", &About::default(), NOW).unwrap();
    assert_eq!(
        (v(&q, a), v(&q, b)),
        (("Asha".into(), 1), ("Asha K".into(), 2))
    );
    assert!(
        set_profile(&n, &mut q, &"x".repeat(65), &About::default(), NOW)
            .unwrap_err()
            .contains("too long")
    );
    // The bio and the experience travel with the name, cleaned, and have a cap of their own.
    let c = set_profile(
        &n,
        &mut q,
        "Asha",
        &About {
            bio: " nurse\u{7}\nnights ".into(),
            experience: "10 years".into(),
            ..Default::default()
        },
        NOW,
    )
    .unwrap();
    let e = q.entries.iter().find(|e| e.id == c).unwrap();
    assert!(
        matches!(&e.intent, Intent::Publish { bio, experience, .. } if bio == "nurse\nnights" && experience == "10 years")
    );
    assert!(set_profile(
        &n,
        &mut q,
        "Asha",
        &About {
            bio: "x".repeat(501),
            ..Default::default()
        },
        NOW
    )
    .unwrap_err()
    .contains("bio"));
    assert!(set_profile(
        &n,
        &mut q,
        "Asha",
        &About {
            experience: "x".repeat(501),
            ..Default::default()
        },
        NOW
    )
    .unwrap_err()
    .contains("experience"));
    // Links are cleaned like the texts and refused when they are not known labels.
    let d = set_profile(
        &n,
        &mut q,
        "Asha",
        &About {
            socials: vec![("GitHub".into(), "https://github.com/a".into())],
            private: true,
            ..Default::default()
        },
        NOW,
    )
    .unwrap();
    let e = q.entries.iter().find(|e| e.id == d).unwrap();
    assert!(
        matches!(&e.intent, Intent::Publish { socials, private: true, .. } if *socials == [("github".to_string(), "github.com/a".to_string())])
    );
    assert!(set_profile(
        &n,
        &mut q,
        "Asha",
        &About {
            socials: vec![("blog".into(), "a.b".into())],
            ..Default::default()
        },
        NOW
    )
    .is_err());
    q.entries.retain(|e| e.id != c && e.id != d);
    assert_eq!(q.entries.len(), 2);
    assert_eq!(q.entries[0].state, St::Preparing);
}

#[test]
fn a_join_request_is_signed_twice_and_kept() {
    let w = World::new();
    let n = node(&w, 4);
    let mut q = locked(&w);
    let (req, id) = join(&n, &mut q, NOW);
    assert_eq!(req.len(), 290);
    let (body, _) = crate::joinreq::parse(&req).unwrap();
    assert_eq!(
        (body.user_account, body.pukaar_ed_pk, body.community_id),
        (acct(4), pk(4), w.community_id())
    );
    assert!(check_join_request(
        req.as_slice().try_into().unwrap(),
        &w.community_id(),
        None,
        NOW
    )
    .is_ok());
    assert_eq!(q.mine.as_deref(), Some(&req[..]));
    assert!(
        matches!(&q.entries.iter().find(|e| e.id == id).unwrap().intent, Intent::Publish { name, version: 1, .. } if name.is_empty())
    );
    // It survives a restart: `my_identity.pending` stays "requested".
    q.save();
    assert!(Queue::load(&w.dir).mine.is_some());
}

#[test]
fn a_new_community_has_its_files_and_the_first_profile_behind_it() {
    let w = World::new();
    let g = writes::genesis(r#"{"Genesis":{"name":"Dhun","admin_name":"Asha","categories":["water"],"locations":[{"code":"W-01","label":"Tap","group":"Water"}],"sla_ack_h":24,"sla_fix_h":72,"max_open_per_author":5}}"#).unwrap();
    let ns = new_community(&key(1), &g).unwrap();
    assert_eq!(ns.community_id, seed::community_id(&acct(1), &ns.salt));
    assert_eq!(
        Details::from_bytes(&ns.blobs[0].bytes).unwrap().name,
        "Dhun"
    );
    assert_eq!(
        Details::from_bytes(&ns.blobs[0].bytes).unwrap().schema,
        DETAILS_SCHEMA
    );
    assert_eq!(
        Places::from_bytes(&ns.blobs[1].bytes).unwrap().places.len(),
        1
    );
    // The creator opens the first keyring and holds the community key of epoch 1.
    let ring = profile::keyring_from_bytes(&ns.blobs[2].bytes).unwrap();
    assert_eq!(profile::open_keyring(&ring, &key(1)).unwrap().len(), 1);
    assert_eq!(profile::entries(&ring).unwrap(), vec![(acct(1), pk(1))]);
    let n = Node::join(key(1), ns.community_id);
    let community_id = ns.community_id;
    let id = create_community(&n, &mut locked(&w), ns, "Asha", NOW);
    let q = locked(&w);
    let mine: Vec<_> = q
        .entries
        .iter()
        .filter(|e| e.community == community_id)
        .collect();
    assert_eq!(
        (mine[0].id, mine[0].intent.name(), mine[0].blobs.len()),
        (id, "create_community", 3)
    );
    assert_eq!(
        (mine[1].intent.name(), mine[1].state),
        ("profile", St::Preparing)
    );
    assert!(matches!(&mine[1].intent, Intent::Publish { name, version: 1, .. } if name == "Asha"));
}

#[test]
fn status_has_the_shape_of_chain_status() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Resident));
    let n = node(&w, 1);
    let mut q = locked(&w);
    grant(&n, &mut q, &hexk(2), "steward", "R", NOW).unwrap();
    let s = status(&n, &q, NOW);
    assert_eq!(
        (
            s["key"].as_str(),
            s["waiting"].as_u64(),
            s["refresh_waiting"].as_u64()
        ),
        (Some("not imported yet"), Some(1), Some(0))
    );
    let w0 = &s["writes"][0];
    for f in [
        "id", "kind", "state", "tx", "reason", "items", "accounts", "waited_s",
    ] {
        assert!(w0.get(f).is_some(), "writes[0] has {f}");
    }
    assert_eq!(
        (w0["kind"].as_str(), w0["state"].as_str()),
        (Some("set_role"), Some("waiting"))
    );
    assert_eq!(
        w0["accounts"],
        serde_json::json!([crate::chain::b58(&acct(2))]),
        "the row of the member is found by its account"
    );
    assert_eq!(
        w0["changes"],
        serde_json::json!([{ "account": crate::chain::b58(&acct(2)), "what": "Role changed to Steward" }]),
        "Send changes can list what goes out"
    );
    let _ = PROGRAM;
    // The balance of our account comes from the cached read (null before the first one), in lepta.
    assert_eq!(s["balance_lepta"].as_u64(), Some(100_000_000));
    assert_eq!(
        (s["floor_lepta"].as_u64(), s["low_lepta"].as_u64()),
        (Some(4_600_000), Some(10_600_000))
    );
    assert_eq!(s["account"], crate::chain::b58(&n.account));
}

/// Member `n` that the chain shows as removed by member 1.
fn removed(w: &World, n: u8) -> Member {
    let mut m = w.member(n, Role::Admin);
    m.status = MemberStatus::Removed;
    m.revoked = Some(pukaar_communities_rules::Revocation {
        by: acct(1),
        at_ms: 5_000,
        reason_sha256: [8; 32],
    });
    m
}

/// The keyring entries of members 1 and 2, then the next epoch that leaves 2 out (what a revoke makes).
fn rotate_keyring(w: &World, chain: &SharedChain, keep: &[u8]) {
    let ents: Vec<_> = keep.iter().map(|n| (acct(*n), pk(*n))).collect();
    chain.lock().unwrap().set_keyring(&ents);
    refresh(chain, &*w.rpc);
}

fn removed_keys(c: &SharedChain) -> Vec<Value> {
    c.lock().unwrap().people_json(&Default::default())["revoked"]
        .as_array()
        .unwrap()
        .iter()
        .map(|r| r["key"].clone())
        .collect()
}

#[test]
fn a_removed_member_stays_in_the_removed_list_after_the_keyring_rotates() {
    let w = World::new();
    w.put_member(&removed(&w, 2));
    let c = Chain::shared(PROGRAM, w.community_id(), acct(1));
    c.lock().unwrap().persist_in(&w.dir);
    rotate_keyring(&w, &c, &[1, 2]);
    assert_eq!(removed_keys(&c), vec![json!(hexk(2))]);
    // The revoke made a new keyring without member 2: the list keeps them.
    rotate_keyring(&w, &c, &[1]);
    assert_eq!(
        removed_keys(&c),
        vec![json!(hexk(2))],
        "left out of the keyring, still listed"
    );
    // A restart: the accounts come back from the file, with no keyring of the old epoch.
    let again = Chain::shared(PROGRAM, w.community_id(), acct(1));
    again.lock().unwrap().persist_in(&w.dir);
    rotate_keyring(&w, &again, &[1]);
    assert_eq!(
        removed_keys(&again),
        vec![json!(hexk(2))],
        "after a restart"
    );
}

#[test]
fn the_queue_brings_back_a_removed_member_that_no_keyring_lists() {
    let w = World::new();
    w.put_member(&removed(&w, 2));
    w.push(
        Intent::Revoke {
            items: vec![RevokeReq {
                user: acct(2),
                key: pk(2),
                reason: "spam".into(),
            }],
        },
        St::Done,
        vec![],
    );
    let c = Chain::shared(PROGRAM, w.community_id(), acct(1));
    let mut n = Node::join(key(1), w.community_id());
    n.attach_chain(c.clone());
    rotate_keyring(&w, &c, &[1]);
    assert!(removed_keys(&c).is_empty(), "nothing knows member 2 yet");
    remember_known(&n, &locked(&w));
    refresh(&c, &*w.rpc);
    assert_eq!(removed_keys(&c), vec![json!(hexk(2))]);
}

#[test]
fn a_removed_member_gets_a_reason_and_no_storage_error() {
    let w = World::new();
    w.put_member(&removed(&w, 2));
    // Epoch 2 of the keyring leaves member 2 out.
    let ring = profile::rotate(
        &w.community_id(),
        &mut std::collections::BTreeMap::from([(1, [9; 32])]),
        &[(acct(1), pk(1))],
    )
    .unwrap();
    let bytes = profile::keyring_to_bytes(&ring);
    let mut s = w.community.clone();
    (s.key_epoch, s.keyring_cid, s.keyring_sha256) =
        (2, w.store.put(&bytes), crate::event::sha256(&bytes));
    w.put_community(&s);
    let c = Chain::shared(PROGRAM, w.community_id(), acct(2));
    refresh(&c, &*w.rpc);
    let fx = crate::fetch::Fetched::shared();
    crate::fetch::fetch_cycle(&*w.store, &c, &fx, &key(2));
    assert!(
        fx.lock().unwrap().status_json()["error"].is_null(),
        "not in the keyring is not a storage fault"
    );
    let mut n = Node::join(key(2), w.community_id());
    n.attach_chain(c);
    let v = status(&n, &locked(&w), NOW);
    assert!(v["reason"].as_str().unwrap().contains("role was removed"));
    // A member with a role has no reason.
    w.put_member(&w.member(3, Role::Resident));
    let mut ok = Node::join(key(3), w.community_id());
    let c3 = Chain::shared(PROGRAM, w.community_id(), acct(3));
    refresh(&c3, &*w.rpc);
    ok.attach_chain(c3);
    assert!(status(&ok, &locked(&w), NOW)["reason"].is_null());
}

#[test]
fn a_spent_request_is_not_waiting_so_a_removed_member_sees_the_removal() {
    let w = World::new();
    let mut q = locked(&w);
    let n = node(&w, 2);
    assert!(!request_waits(&n, &q), "no request sent");
    let (req, _) = join(&n, &mut q, NOW);
    assert!(request_waits(&n, &q), "sent, the chain has no record");
    // The chain used it (the member was approved, then removed): the record keeps its nonce.
    let mut m = removed(&w, 2);
    m.last_req_nonce = crate::joinreq::parse(&req).unwrap().0.nonce;
    w.put_member(&m);
    refresh(&w.chain, &*w.rpc);
    assert!(!request_waits(&n, &q));
    // A new request has a higher nonce and waits again.
    join(&n, &mut q, NOW + 1);
    assert!(request_waits(&n, &q));
}

fn request_of(n: u8, w: &World, nonce: u64) -> Vec<u8> {
    joinreq::build(
        &key(n),
        &derive_lez_secret(&[n; 32]),
        w.community_id(),
        nonce,
        NOW + REQUEST_VALID_MS,
    )
    .to_vec()
}

fn decline_of(wire: &[u8]) -> (Key, Key, Key, Vec<u8>) {
    let Some(Wire::JoinDecline {
        community,
        request_id,
        admin,
        sig,
    }) = Wire::decode(wire)
    else {
        panic!("not a decline")
    };
    (community, request_id, admin, sig)
}

#[test]
fn reject_hides_a_request_for_good_and_a_new_one_shows_again() {
    let w = World::new();
    let admin = node(&w, 1);
    let community = w.community_id();
    let mut q = locked(&w);
    let req = request_of(4, &w, NOW);
    assert!(q.keep_request(&community, &req, NOW));
    assert_eq!(pending_rows(&admin, &q, NOW).len(), 1);
    // Reject writes nothing to the chain and queues nothing.
    reject(&admin, &mut q, &hexk(4), NOW).unwrap();
    assert!(q.entries.is_empty() && w.sent().is_empty());
    assert!(pending_rows(&admin, &q, NOW).is_empty());
    assert!(grant(&admin, &mut q, &hexk(4), "resident", "", NOW)
        .unwrap_err()
        .contains("no join request"));
    assert!(reject(&admin, &mut q, &hexk(4), NOW)
        .unwrap_err()
        .contains("no join request"));
    // Delivery brings the same request again, and an older one: both stay hidden.
    assert!(!q.keep_request(&community, &req, NOW));
    assert!(!q.keep_request(&community, &request_of(4, &w, NOW - 5), NOW));
    // A restart keeps it hidden.
    let again = Queue::load(&w.dir);
    assert!(pending_rows(&admin, &again, NOW).is_empty());
    let mut again = again;
    assert!(!again.keep_request(&community, &req, NOW));
    // A new request of the same key (a new nonce) shows, and only it.
    assert!(again.keep_request(&community, &request_of(4, &w, NOW + 1), NOW));
    assert_eq!(pending_rows(&admin, &again, NOW).len(), 1);
    // Only an admin may reject.
    w.put_member(&w.member(3, Role::Resident));
    let resident = node(&w, 3);
    assert!(reject(&resident, &mut again, &hexk(4), NOW)
        .unwrap_err()
        .starts_with("not allowed"));
    // An approval that waits for the batch is not undone by a reject.
    let item = ApproveReq {
        request: request_of(4, &w, NOW + 1),
        role: 0,
        name: String::new(),
        profile: None,
    };
    again.push(
        community,
        Intent::Approve {
            roster_len: 0,
            items: vec![item],
        },
        St::Held,
        vec![],
        NOW,
    );
    assert!(reject(&admin, &mut again, &hexk(4), NOW)
        .unwrap_err()
        .contains("waits to be sent"));
}

#[test]
fn the_joiner_hears_the_decline_and_can_send_again_also_with_no_admin_online() {
    let w = World::new();
    let admin = node(&w, 1);
    let joiner = node(&w, 4);
    let community = w.community_id();
    let mut aq = locked(&w);
    let mut jq = Queue::load(&w.dir.join("joiner"));
    let (req, _) = join(&joiner, &mut jq, NOW);
    assert!(request_waits(&joiner, &jq));
    assert!(aq.keep_request(&community, &req, NOW));
    let wire = reject(&admin, &mut aq, &hexk(4), NOW).unwrap();
    let (s, id, a, sig) = decline_of(&wire);
    assert_eq!((s, a, id), (community, pk(1), jq.mine_id().unwrap()));
    // The joiner takes it once. A replay finds no request that it sent.
    assert!(on_decline(&joiner, &mut jq, &s, &id, &a, &sig));
    assert!((jq.mine.is_none(), jq.declined) == (true, true) && !request_waits(&joiner, &jq));
    assert!(!on_decline(&joiner, &mut jq, &s, &id, &a, &sig));
    // The state survives a restart.
    assert!(Queue::load(&w.dir.join("joiner")).declined);
    // Send again: a new request, a new profile file, and the declined state is gone.
    let (req2, id2) = join_again(&joiner, &mut jq, NOW + 10).unwrap();
    assert_ne!(req, req2);
    assert!(request_waits(&joiner, &jq) && !jq.declined);
    assert!(jq
        .entries
        .iter()
        .any(|e| e.id == id2 && matches!(e.intent, Intent::Publish { .. })));
    assert!(
        aq.keep_request(&community, &req2, NOW),
        "the admin sees the new request"
    );
    assert_eq!(pending_rows(&admin, &aq, NOW).len(), 1);
    // Cancel and send again while the request waits, with the admin away: it needs nobody.
    let (req3, _) = join_again(&joiner, &mut jq, NOW + 20).unwrap();
    assert!(req3 != req2 && jq.mine.as_deref() == Some(&req3[..]));
    // The old request is still valid on the admin side, and the newest one wins there.
    assert!(aq.keep_request(&community, &req3, NOW));
    assert!(!aq.keep_request(&community, &req2, NOW));
    assert_eq!(pending_rows(&admin, &aq, NOW).len(), 1);
    // A member with a role cannot use it.
    assert!(join_again(&admin, &mut jq, NOW)
        .unwrap_err()
        .contains("role"));
}

#[test]
fn a_forged_or_unsolicited_decline_is_ignored() {
    let w = World::new();
    w.put_member(&w.member(3, Role::Resident));
    let admin = node(&w, 1);
    let joiner = node(&w, 4);
    let mut aq = locked(&w);
    let mut jq = Queue::load(&w.dir.join("joiner"));
    let (req, _) = join(&joiner, &mut jq, NOW);
    let id = jq.mine_id().unwrap();
    let community = w.community_id();
    let good = joinreq::sign_decline(&key(1), &community, &id);
    let mut flipped = good.clone();
    flipped[5] ^= 1;
    let others = request_id(&request_of(5, &w, NOW).try_into().unwrap());
    let cases: Vec<(&str, Key, Key, Key, Vec<u8>)> = vec![
        ("bad signature", community, id, pk(1), flipped),
        (
            "signed by a stranger",
            community,
            id,
            pk(5),
            joinreq::sign_decline(&key(5), &community, &id),
        ),
        (
            "signed by a resident",
            community,
            id,
            pk(3),
            joinreq::sign_decline(&key(3), &community, &id),
        ),
        (
            "a request that we did not send",
            community,
            others,
            pk(1),
            joinreq::sign_decline(&key(1), &community, &others),
        ),
        (
            "another community",
            [9; 32],
            id,
            pk(1),
            joinreq::sign_decline(&key(1), &[9; 32], &id),
        ),
        (
            "signature of another request",
            community,
            id,
            pk(1),
            joinreq::sign_decline(&key(1), &community, &others),
        ),
        ("short signature", community, id, pk(1), good[..63].to_vec()),
    ];
    for (what, s, i, a, sig) in cases {
        assert!(!on_decline(&joiner, &mut jq, &s, &i, &a, &sig), "{what}");
        assert!(jq.mine.is_some() && !jq.declined, "{what}: nothing changed");
    }
    assert!(Wire::decode(
        &Wire::JoinDecline {
            community,
            request_id: id,
            admin: pk(1),
            sig: good[..63].to_vec()
        }
        .encode()
    )
    .is_none());
    // The real one works, so the checks above were not too strict.
    assert!(on_decline(&joiner, &mut jq, &community, &id, &pk(1), &good));
    // An admin cannot decline a request that is not stored or already spent.
    assert!(reject(&admin, &mut aq, &hexk(4), NOW).is_err());
    let _ = req;
}

#[test]
fn a_spent_request_does_not_show_as_waiting_and_cannot_be_approved() {
    let w = World::new();
    let community = w.community_id();
    // Member 2 was approved with this request, then removed: the chain keeps its nonce.
    let req = request_of(2, &w, NOW);
    let mut m = removed(&w, 2);
    m.last_req_nonce = NOW;
    w.put_member(&m);
    let admin = node(&w, 1);
    let _ = joiner(&w, 2, 0);
    let mut q = locked(&w);
    assert!(q.keep_request(&community, &req, NOW));
    assert!(
        pending_rows(&admin, &q, NOW).is_empty(),
        "the chain used this request"
    );
    assert!(grant(&admin, &mut q, &hexk(2), "resident", "", NOW)
        .unwrap_err()
        .contains("no new join request"));
    assert!(q.entries.is_empty());
    // Their new request has a higher nonce: it shows and can be approved.
    assert!(q.keep_request(&community, &request_of(2, &w, NOW + 1), NOW));
    assert_eq!(pending_rows(&admin, &q, NOW).len(), 1);
}

#[test]
fn the_new_wire_message_is_appended_and_old_ones_keep_their_bytes() {
    let tag = |w: Wire| w.encode()[0];
    assert_eq!(tag(Wire::Event(vec![])), 0);
    assert_eq!(tag(Wire::Heads(vec![])), 1);
    assert_eq!(tag(Wire::JoinReq(vec![])), 2);
    assert_eq!(
        tag(Wire::BlobReq {
            cid: "c".into(),
            sha256: [0; 32]
        }),
        6
    );
    assert_eq!(
        tag(Wire::BlobChunk {
            cid: "c".into(),
            sha256: [0; 32],
            index: 0,
            total: 1,
            bytes: vec![1]
        }),
        7
    );
    let d = Wire::JoinDecline {
        community: [1; 32],
        request_id: [2; 32],
        admin: [3; 32],
        sig: vec![4; 64],
    }
    .encode();
    assert_eq!((d[0], d.len()), (8, 1 + 3 * 32 + 1 + 64));
    assert_eq!(tag(Wire::ShowcaseReq(vec![])), 15);
}

// ---- O5: a staff name carries the signature of an admin ----

use crate::event::sha256;
use crate::fetch::fetch_cycle;
use crate::queue::tests::{decode, CLOCK_NOW};
use pukaar_communities_rules::Instruction;

/// Member `n` with `role`, whose chain pointer is a profile file signed by user `signer`.
fn pointed(w: &World, n: u8, role: Role, signer: u8, name: &str, version: u64) {
    let body = profile::Body {
        display_name: name.into(),
        ..Default::default()
    };
    let granted = w.creator.granted_at_ms;
    pointed_with(w, n, role, signer, &body, version, granted);
}

/// `pointed` with a whole body and a joining time.
fn pointed_with(
    w: &World,
    n: u8,
    role: Role,
    signer: u8,
    body: &profile::Body,
    version: u64,
    granted_at_ms: u64,
) {
    let file = profile::build(
        &key(signer),
        &w.community_id(),
        &acct(n),
        version,
        1,
        body,
        None,
        &[pk(1)],
    )
    .unwrap();
    let bytes = profile::to_bytes(&file);
    let mut m = w.member(n, role);
    (
        m.profile_cid,
        m.profile_sha256,
        m.profile_version,
        m.granted_at_ms,
    ) = (w.store.put(&bytes), sha256(&bytes), version, granted_at_ms);
    w.put_member(&m);
}

fn read(
    w: &World,
) -> (
    std::collections::BTreeMap<Key, String>,
    std::collections::BTreeSet<Key>,
) {
    let _ = node(w, 1); // reads the chain
    fetch_cycle(&*w.store, &w.chain, &w.fetched, &key(1));
    fetch_cycle(&*w.store, &w.chain, &w.fetched, &key(1));
    let f = w.fetched.lock().unwrap();
    (f.names.clone(), f.signed.clone())
}

#[test]
fn a_staff_name_counts_only_with_the_signature_of_an_admin() {
    let w = World::new();
    pointed(&w, 2, Role::Resident, 2, "Asha", 1); // a resident signs their own
    pointed(&w, 3, Role::Steward, 3, "Fake Boss", 1); // a steward signs their own: not accepted
    pointed(&w, 4, Role::Steward, 1, "Dr Rao", 1); // an admin signs a steward
    let (names, signed) = read(&w);
    assert_eq!(names.get(&pk(2)).map(String::as_str), Some("Asha"));
    assert_eq!(names.get(&pk(3)), None, "no name until an admin signs one");
    assert_eq!(names.get(&pk(4)).map(String::as_str), Some("Dr Rao"));
    assert_eq!(
        signed,
        [pk(4)].into(),
        "only the admin-signed staff name has the mark"
    );

    // A steward is no admin: their signature does not give a resident a name either.
    pointed(&w, 2, Role::Resident, 3, "Asha by a steward", 2);
    assert_eq!(
        read(&w).0.get(&pk(2)).map(String::as_str),
        Some("Asha"),
        "the old name stays"
    );

    // Promotion: the own name of a resident stops counting at once.
    pointed(&w, 2, Role::Steward, 2, "Asha", 1);
    let (names, signed) = read(&w);
    assert_eq!((names.get(&pk(2)), signed.contains(&pk(2))), (None, false));
    // The admin signs it: it shows with the mark.
    pointed(&w, 2, Role::Steward, 1, "Asha", 2);
    let (names, signed) = read(&w);
    assert_eq!(
        (
            names.get(&pk(2)).map(String::as_str),
            signed.contains(&pk(2))
        ),
        (Some("Asha"), true)
    );
}

#[test]
fn the_own_announce_of_a_staff_member_is_not_used_or_refreshed() {
    let w = World::new();
    pointed(&w, 2, Role::Resident, 2, "Asha", 1);
    pointed(&w, 3, Role::Steward, 3, "", 1);
    let n = node(&w, 1);
    for (who, cid) in [(2u8, "zAsha"), (3, "zBoss")] {
        let a = Announce::sign(&key(who), w.community_id(), 5, cid, [9; 32]);
        assert!(w.fetched.lock().unwrap().note_announce(a));
    }
    let q = locked(&w);
    let items = refresh_items(&n, &q);
    assert_eq!(
        items.iter().map(|i| i.user).collect::<Vec<_>>(),
        vec![acct(2)],
        "the resident only"
    );
}

#[test]
fn the_own_announce_of_an_admin_is_read_and_refreshed() {
    let w = World::new();
    pointed(&w, 4, Role::Admin, 4, "Dr Rao", 1);
    let body = profile::Body {
        display_name: "Dr Rao".into(),
        bio: "new bio".into(),
        ..Default::default()
    };
    let file = profile::build(
        &key(4),
        &w.community_id(),
        &acct(4),
        2,
        1,
        &body,
        None,
        &[pk(1)],
    )
    .unwrap();
    let bytes = profile::to_bytes(&file);
    let a = Announce::sign(
        &key(4),
        w.community_id(),
        2,
        &w.store.put(&bytes),
        sha256(&bytes),
    );
    assert!(w.fetched.lock().unwrap().note_announce(a));
    read(&w);
    assert_eq!(
        w.fetched.lock().unwrap().about[&pk(4)].bio,
        "new bio",
        "staff who are admins show their announce at once"
    );
    let (n, q) = (node(&w, 1), locked(&w));
    assert_eq!(
        refresh_items(&n, &q)
            .iter()
            .map(|i| i.user)
            .collect::<Vec<_>>(),
        vec![acct(4)],
        "and the next batch refreshes the pointer"
    );
}

#[test]
fn a_steward_cannot_set_their_own_name_but_others_can() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Steward));
    w.put_member(&w.member(3, Role::Resident));
    let mut q = locked(&w);
    assert_eq!(
        set_profile(&node(&w, 2), &mut q, "Boss", &About::default(), NOW).unwrap_err(),
        STAFF_NAME
    );
    assert!(q.entries.is_empty(), "nothing is queued");
    set_profile(&node(&w, 3), &mut q, "Asha", &About::default(), NOW).unwrap();
    set_profile(&node(&w, 1), &mut q, "Admin", &About::default(), NOW).unwrap();
    assert_eq!(q.entries.len(), 2);
}

#[test]
fn only_an_admin_signs_a_staff_name_and_the_versions_grow() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Steward));
    w.put_member(&w.member(3, Role::Resident));
    w.put_member(&w.member(4, Role::Admin));
    let mut q = locked(&w);
    let (admin, boss, steward, resident) = (node(&w, 4), node(&w, 1), node(&w, 2), node(&w, 3));
    let queued = |q: &Queue, id: u64| match &q.entries.iter().find(|e| e.id == id).unwrap().intent {
        Intent::StaffName {
            user,
            key,
            name,
            version,
        } => (*user, *key, name.clone(), *version),
        i => panic!("{i:?}"),
    };
    let id = set_staff_name(&admin, &mut q, &hexk(2), "  Dr Rao ", NOW).unwrap();
    assert_eq!(queued(&q, id), (acct(2), pk(2), "Dr Rao".into(), 1));
    assert_eq!(
        q.entries.iter().find(|e| e.id == id).unwrap().state,
        St::Preparing
    );
    let id2 = set_staff_name(&admin, &mut q, &hexk(2), "Dr Rao Jr", NOW).unwrap();
    assert_eq!(
        (queued(&q, id2).2, q.entries.len()),
        ("Dr Rao Jr".into(), 1),
        "a name that did not start is replaced"
    );
    q.entries[0].state = St::Queued; // started: the next one must get a higher version
    let id2 = set_staff_name(&admin, &mut q, &hexk(2), "Dr Rao III", NOW).unwrap();
    assert_eq!(queued(&q, id2).3, 2, "a later edit gets a higher version");
    assert!(set_staff_name(&admin, &mut q, &hexk(3), "Asha", NOW)
        .unwrap_err()
        .contains("resident sets their own"));
    assert!(set_staff_name(&admin, &mut q, &hexk(2), " ", NOW).is_err());
    assert!(set_staff_name(&admin, &mut q, &hexk(1), "Boss", NOW)
        .unwrap_err()
        .contains("only a super admin"));
    assert!(
        set_staff_name(&admin, &mut q, &hexk(4), "Me", NOW).is_ok(),
        "an admin names themselves"
    );
    assert!(set_staff_name(&boss, &mut q, &hexk(4), "Admin Four", NOW).is_ok());
    assert!(set_staff_name(&steward, &mut q, &hexk(2), "Me", NOW)
        .unwrap_err()
        .starts_with("not allowed"));
    assert!(set_staff_name(&resident, &mut q, &hexk(2), "Me", NOW)
        .unwrap_err()
        .starts_with("not allowed"));
}

#[test]
fn a_promotion_queues_the_signed_name_with_the_role_change() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Resident));
    let n = node(&w, 1);
    let mut q = locked(&w);
    grant(&n, &mut q, &hexk(2), "steward", "Ravi", NOW).unwrap();
    let kinds: Vec<(&str, St)> = q
        .entries
        .iter()
        .map(|e| (e.intent.name(), e.state))
        .collect();
    assert_eq!(
        kinds,
        vec![("set_role", St::Held), ("staff_name", St::Preparing)]
    );
    // A demotion to resident queues no name.
    drop(q);
    let w = World::new();
    w.put_member(&w.member(2, Role::Steward));
    let n = node(&w, 1);
    let mut q = locked(&w);
    grant(&n, &mut q, &hexk(2), "resident", "", NOW).unwrap();
    assert_eq!(q.entries.len(), 1);
}

#[test]
fn an_approval_as_staff_signs_the_name_with_the_admin_key() {
    let w = World::new();
    let mut req = joiner(&w, 4, writes::role_code(Role::Steward));
    req.name = "Dr Rao".into();
    w.push(
        Intent::Approve {
            roster_len: 0,
            items: vec![req],
        },
        St::Preparing,
        vec![],
    );
    w.tick(T0);
    let e = w.q.lock().unwrap().entries[0].clone();
    assert_eq!(e.state, St::Queued);
    let Intent::Approve { items, .. } = &e.intent else {
        panic!()
    };
    let p = items[0].profile.clone().unwrap();
    let file = profile::from_bytes(&w.store.get(&p.cid)).unwrap();
    assert_eq!(
        (file.pukaar_key.as_str(), file.user.as_str()),
        (hexk(1).as_str(), hex::encode(acct(4)).as_str()),
        "the admin signed it for the joiner"
    );
    profile::verify(&file).unwrap();
    let keys = profile::open_keyring(
        &profile::keyring_from_bytes(&e.blobs[0].bytes).unwrap(),
        &key(4),
    )
    .unwrap();
    assert_eq!(
        profile::open(&file, &key(4), &keys).unwrap().display_name,
        "Dr Rao",
        "the joiner reads it with the community key"
    );
    assert_eq!((sha256(&w.store.get(&p.cid)), p.version), (p.sha, 1));
}

#[test]
fn a_staff_name_is_uploaded_and_sent_as_one_profile_pointer() {
    let w = World::new();
    w.put_member(&w.member(3, Role::Steward));
    let id = w.push(
        Intent::StaffName {
            user: acct(3),
            key: pk(3),
            name: "Dr Rao".into(),
            version: 1,
        },
        St::Preparing,
        vec![],
    );
    w.tick(T0);
    let e = w.entry(id);
    assert_eq!(e.state, St::Queued);
    let file = profile::from_bytes(&e.blobs[0].bytes).unwrap();
    profile::verify(&file).unwrap();
    assert_eq!(
        (file.pukaar_key.as_str(), file.user.as_str(), file.version),
        (hexk(1).as_str(), hex::encode(acct(3)).as_str(), 1)
    );
    w.tick(T0 + 1);
    let Instruction::SetProfileBatch(ix) = decode(&w.sent()[0]) else {
        panic!("not set_profile_batch")
    };
    assert_eq!(ix.items.len(), 1);
    let (cid, sha) = (e.blobs[0].cid.clone().unwrap(), sha256(&e.blobs[0].bytes));
    assert_eq!(
        (
            ix.items[0].user,
            ix.items[0].cid.clone(),
            ix.items[0].sha256,
            ix.items[0].version
        ),
        (acct(3), cid, sha, 1)
    );
    assert_eq!(ix.auth.now_ms, crate::rpc::claim_of(CLOCK_NOW));
    // The chain shows the version: the entry is done and nothing is sent again.
    let mut m = w.read_member(3);
    m.profile_version = 1;
    w.put_member(&m);
    w.poll_next(crate::queue::Poll::Included);
    w.tick(T0 + 10_000);
    w.tick(T0 + 20_000);
    assert_eq!(w.entry(id).state, St::Done);
    assert_eq!(w.sent().len(), 1);
}

// ---- anchor ----

struct Offline;
impl crate::rpc::Rpc for Offline {
    fn call(&self, _: &str, _: serde_json::Value) -> Result<String, String> {
        Err("offline".into())
    }
}

/// A node of member `n` that holds one event, so that its record has a root.
fn node_with_event(w: &World, n: u8) -> Node {
    let mut nd = node(w, n);
    nd.publish(
        Body::Report {
            category: "water".into(),
            location: "W-01".into(),
            landmark: String::new(),
            text: "leak".into(),
        },
        10,
    )
    .unwrap();
    nd
}

#[test]
fn an_active_member_queues_one_anchor_for_the_record_as_it_is() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Resident));
    let n = node_with_event(&w, 2);
    let mut q = locked(&w);
    let id = anchor(&n, &mut q, &*w.rpc, &PROGRAM, NOW).unwrap();
    let e = q.entries.iter().find(|e| e.id == id).unwrap();
    let cp = crate::checkpoint::checkpoint_now(&n.store, &n.key);
    assert_eq!(e.state, St::Queued, "no file to prepare");
    assert!(
        matches!(&e.intent, Intent::Anchor { heads_root, n_events: 1, signer } if *heads_root == cp.heads_root && *signer == pk(2))
    );
    // The same record twice is one write.
    assert!(anchor(&n, &mut q, &*w.rpc, &PROGRAM, NOW)
        .unwrap_err()
        .contains("being anchored already"));
    assert_eq!(q.open(&w.community_id()).count(), 1);
}

#[test]
fn a_record_that_is_anchored_already_is_refused_before_anything_is_queued() {
    let w = World::new();
    let n = node_with_event(&w, 1);
    let cp = crate::checkpoint::checkpoint_now(&n.store, &n.key);
    let rec = pukaar_communities_rules::CheckpointRecord {
        community_id: w.community_id(),
        heads_root: cp.heads_root,
        n_events: 1,
        signer_pk: pk(1),
        sig_r: [0; 32],
        sig_s: [0; 32],
    };
    w.rpc.put(
        &crate::chain::checkpoint_pda(&PROGRAM, &w.community_id(), &cp.heads_root),
        &PROGRAM,
        rec.encode(),
    );
    let mut q = locked(&w);
    let why = anchor(&n, &mut q, &*w.rpc, &PROGRAM, NOW).unwrap_err();
    assert!(
        why.contains("already anchored") && why.contains("nothing was paid"),
        "{why}"
    );
    assert_eq!(q.entries.len(), 0);
}

#[test]
fn an_anchor_is_refused_without_a_role_without_events_and_without_a_chain_read() {
    let w = World::new();
    let mut q = locked(&w);
    // No role: member 9 has no record on the chain.
    let stranger = node_with_event(&w, 9);
    assert!(anchor(&stranger, &mut q, &*w.rpc, &PROGRAM, NOW)
        .unwrap_err()
        .contains("not an approved member"));
    // A member with an empty record.
    let empty = node(&w, 1);
    assert!(anchor(&empty, &mut q, &*w.rpc, &PROGRAM, NOW)
        .unwrap_err()
        .contains("nothing to anchor"));
    // The chain cannot be read: the paid call is not queued.
    let n = node_with_event(&w, 1);
    let why = anchor(&n, &mut q, &Offline, &PROGRAM, NOW).unwrap_err();
    assert!(
        why.starts_with("Could not read the chain, so nothing was sent"),
        "{why}"
    );
    assert_eq!(q.entries.len(), 0);
}

#[test]
fn the_anchor_that_this_device_saw_replaces_an_older_one_in_community_info() {
    let w = World::new();
    let n = node(&w, 1);
    let mut q = locked(&w);
    assert!(last_anchor(&n, &q, 0).is_none());
    q.last_anchor = Some(crate::queue::AnchorNote {
        community: w.community_id(),
        heads_root: [3; 32],
        n_events: 12,
        block: 77,
        at_ms: 9_000_000,
        tx: None,
    });
    let a = last_anchor(&n, &q, 0).unwrap();
    assert_eq!(
        (
            a["ts"].as_u64(),
            a["block"].as_u64(),
            a["events_covered"].as_u64(),
            a["reproducible"].as_bool()
        ),
        (Some(9_000), Some(77), Some(12), Some(true))
    );
    assert!(
        last_anchor(&n, &q, 9_000).is_none(),
        "the one in the record is as new"
    );
}

/// What the member page of `who` gets from the node of member 1, after the fetchers ran.
fn page(w: &World, who: u8) -> Value {
    page_as(w, 1, who)
}

fn page_as(w: &World, viewer: u8, who: u8) -> Value {
    let mut n = node(w, viewer);
    n.apply_fetched();
    serde_json::from_str(&n.member_profile_json(&hexk(who)).unwrap()).unwrap()
}

#[test]
fn a_member_page_has_the_profile_the_role_the_joining_time_and_the_pointer_state() {
    let w = World::new();
    let body = profile::Body {
        display_name: "Asha".into(),
        bio: "nurse".into(),
        experience: "10 years".into(),
        socials: vec![
            ("github".into(), "github.com/asha".into()),
            ("blog".into(), "bad".into()),
        ],
        ..Default::default()
    };
    pointed_with(&w, 2, Role::Resident, 2, &body, 1, 1_700_000_000_000);
    read(&w);
    let v = page(&w, 2);
    assert_eq!(
        (
            v["name"].as_str(),
            v["role"].as_str(),
            v["state"].as_str(),
            v["pointer"].as_str()
        ),
        (
            Some("Asha"),
            Some("Resident"),
            Some("ready"),
            Some("on_chain")
        )
    );
    assert_eq!(
        (
            v["bio"].as_str(),
            v["experience"].as_str(),
            v["granted_at_ms"].as_u64()
        ),
        (Some("nurse"), Some("10 years"), Some(1_700_000_000_000))
    );
    assert_eq!(
        v["socials"],
        json!([["github", "github.com/asha"]]),
        "a link with an unknown label is dropped"
    );
    assert_eq!(
        (v["own"].as_bool(), page(&w, 1)["own"].as_bool()),
        (Some(false), Some(true))
    );
    // A newer announce that the chain does not hold yet.
    assert!(w.fetched.lock().unwrap().note_announce(Announce::sign(
        &key(2),
        w.community_id(),
        2,
        "zNew",
        [9; 32]
    )));
    let v = page(&w, 2);
    assert_eq!(
        (v["pointer"].as_str(), v["announced_version"].as_u64()),
        (Some("announced"), Some(2))
    );
    // A stranger and junk are errors.
    let n = node(&w, 1);
    assert!(n.member_profile_json(&hexk(9)).is_err() && n.member_profile_json("zz").is_err());
}

#[test]
fn a_member_page_says_loading_none_or_removed() {
    let w = World::new();
    let mut gone = w.member(3, Role::Resident);
    gone.status = MemberStatus::Removed;
    w.put_member(&gone);
    let mut waiting = w.member(2, Role::Resident);
    waiting.profile_cid = "zMissing".into(); // the file is not in Storage
    w.put_member(&waiting);
    read(&w);
    let (loading, removed) = (page(&w, 2), page(&w, 3));
    assert_eq!(
        (loading["state"].as_str(), loading["name"].is_null()),
        (Some("loading"), true)
    );
    assert_eq!(
        (
            removed["state"].as_str(),
            removed["removed"].as_bool(),
            removed["role"].is_null()
        ),
        (Some("none"), Some(true), true)
    );
}

#[test]
fn a_private_profile_shows_other_members_the_name_and_role_only() {
    let w = World::new();
    let body = profile::Body {
        display_name: "Asha".into(),
        bio: "nurse".into(),
        socials: vec![("github".into(), "github.com/asha".into())],
        private: true,
        ..Default::default()
    };
    pointed_with(&w, 2, Role::Resident, 2, &body, 1, 1_700_000_000_000);
    read(&w);
    let seen = page(&w, 2);
    assert_eq!(
        (
            seen["name"].as_str(),
            seen["role"].as_str(),
            seen["state"].as_str(),
            seen["private"].as_bool()
        ),
        (Some("Asha"), Some("Resident"), Some("private"), Some(true))
    );
    assert!(
        seen["bio"].is_null() && seen["socials"].is_null(),
        "nothing of the profile leaves the node"
    );
    // The owner still sees it all, and edits it from there.
    let own = page_as(&w, 2, 2);
    assert_eq!(
        (
            own["state"].as_str(),
            own["bio"].as_str(),
            own["private"].as_bool()
        ),
        (Some("ready"), Some("nurse"), Some(true))
    );
    let mut n = node(&w, 2);
    n.apply_fetched();
    let me: Value = serde_json::from_str(&n.identity_json()).unwrap();
    assert_eq!(
        (me["bio"].as_str(), me["private"].as_bool()),
        (Some("nurse"), Some(true))
    );
}

// ---- backup pointer ----

fn pointer(w: &World, cid: &str) -> pukaar_communities_rules::BackupPointer {
    pukaar_communities_rules::BackupPointer {
        version: 1,
        community_id: w.community_id(),
        user: acct(2),
        cid: cid.into(),
        sha256: [6; 32],
        rev: 1,
        updated_at_ms: 1,
    }
}

#[test]
fn a_member_queues_a_backup_pointer_and_a_stranger_does_not() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Resident));
    let mut q = locked(&w);
    let id = backup_push(&node(&w, 2), &mut q, "cidtwo", [6; 32], NOW).unwrap();
    let e = q.entries.iter().find(|e| e.id == id).unwrap();
    assert_eq!(
        (e.state, &e.intent),
        (
            St::Queued,
            &Intent::Backup {
                cid: "cidtwo".into(),
                sha: [6; 32]
            }
        )
    );
    assert!(backup_push(&node(&w, 9), &mut q, "cidnine", [6; 32], NOW)
        .unwrap_err()
        .contains("not an approved member"));
    assert_eq!(q.entries.len(), 1);
}

#[test]
fn a_restore_takes_the_cid_from_the_chain_and_a_typed_cid_only_as_a_fallback() {
    let w = World::new();
    let at = crate::chain::backup_pda(&PROGRAM, &w.community_id(), &acct(2));
    // Nothing on the chain: the typed CID is used, and without one the error says what to do.
    let typed =
        restore_source(&*w.rpc, &PROGRAM, &w.community_id(), &acct(2), " typedcid ").unwrap();
    assert_eq!((typed.cid.as_str(), typed.sha), ("typedcid", None));
    assert!(
        restore_source(&*w.rpc, &PROGRAM, &w.community_id(), &acct(2), "")
            .unwrap_err()
            .contains("no backup")
    );
    // The chain holds one: it wins over the typed CID, and its SHA-256 is kept.
    w.rpc.put(&at, &PROGRAM, pointer(&w, "chaincid").encode());
    let src = restore_source(&*w.rpc, &PROGRAM, &w.community_id(), &acct(2), "typedcid").unwrap();
    assert_eq!((src.cid.as_str(), src.sha), ("chaincid", Some([6; 32])));
    // The chain cannot be read: the typed CID still works.
    assert_eq!(
        restore_source(&Offline, &PROGRAM, &w.community_id(), &acct(2), "typedcid")
            .unwrap()
            .cid,
        "typedcid"
    );
    assert!(
        restore_source(&Offline, &PROGRAM, &w.community_id(), &acct(2), "")
            .unwrap_err()
            .contains("Could not read the chain")
    );
}

#[test]
fn a_file_that_does_not_match_the_chain_hash_is_refused() {
    let src = BackupSource {
        cid: "c".into(),
        sha: Some(crate::event::sha256(b"good")),
    };
    assert_eq!(src.verify(b"good".to_vec()), Ok(b"good".to_vec()));
    assert!(src
        .verify(b"evil".to_vec())
        .unwrap_err()
        .contains("does not match"));
    assert_eq!(
        BackupSource {
            cid: "c".into(),
            sha: None
        }
        .verify(b"any".to_vec()),
        Ok(b"any".to_vec())
    );
}

#[test]
fn only_an_active_member_adds_projects_and_the_caps_hold() {
    let w = World::new();
    let mut q = locked(&w);
    let form = |name: &str| {
        json!({ "name": name, "repo": "https://github.com/asha/tap", "links": [["live", "https://tap.dev"], ["code", ""]] }).to_string()
    };
    assert_eq!(
        showcase_save(&node(&w, 9), &mut q, &form("Tap"), NOW).unwrap_err(),
        SHOWCASE_MEMBERS_ONLY,
        "a joiner who waits"
    );
    let n = node(&w, 1);
    let id = showcase_save(&n, &mut q, &form("Tap"), NOW).unwrap();
    let Some(Intent::PublishShowcase {
        version,
        projects,
        fetch,
    }) = q
        .entries
        .iter()
        .find(|e| e.id == id)
        .map(|e| e.intent.clone())
    else {
        panic!()
    };
    assert_eq!(
        (
            version,
            projects[0].repo.as_str(),
            projects[0].links.len(),
            fetch,
        ),
        (1, "asha/tap", 1, vec![projects[0].id.clone()])
    );
    // A second save before the first asked GitHub replaces it and keeps its fetch.
    let pid = projects[0].id.clone();
    let edit = json!({ "id": pid, "name": "Tap 2", "repo": "asha/tap" }).to_string();
    showcase_save(&n, &mut q, &edit, NOW).unwrap();
    let jobs: Vec<_> = q
        .entries
        .iter()
        .filter_map(|e| match &e.intent {
            Intent::PublishShowcase { version, fetch, .. } => Some((*version, fetch.clone())),
            _ => None,
        })
        .collect();
    assert_eq!(jobs, vec![(2, vec![pid.clone()])]);
    for i in 0..5 {
        showcase_save(&n, &mut q, &form(&format!("P{i}")), NOW).unwrap();
    }
    assert!(showcase_save(&n, &mut q, &form("Seventh"), NOW)
        .unwrap_err()
        .contains("the most allowed"));
    let r = showcase_refresh(&n, &mut q, &pid, NOW).unwrap();
    // The worker asked GitHub at NOW: the next refresh within 10 minutes is refused.
    if let Some(Intent::PublishShowcase {
        projects, fetch, ..
    }) = q
        .entries
        .iter_mut()
        .find(|e| e.id == r)
        .map(|e| &mut e.intent)
    {
        projects.iter_mut().for_each(|p| p.fetched_ms = NOW);
        fetch.clear();
    }
    assert!(showcase_refresh(&n, &mut q, &pid, NOW + 60_000)
        .unwrap_err()
        .contains("less than 10 minutes"));
    showcase_refresh(&n, &mut q, &pid, NOW + REFRESH_EVERY_MS).unwrap();
    showcase_remove(&n, &mut q, &pid, NOW).unwrap();
    assert_eq!(own_showcase(&n, &q).1.len(), 5);
    assert!(showcase_remove(&n, &mut q, &pid, NOW).is_err());
    let v = showcase_json(&n, &q);
    assert_eq!(
        (
            v["mine"].as_u64(),
            v["can_add"].as_bool(),
            v["projects"][0]["own"].as_bool()
        ),
        (Some(5), Some(true), Some(true))
    );
}

#[test]
fn a_picked_cover_goes_with_the_job_stays_on_edits_and_gives_way_to_the_github_card() {
    let w = World::new();
    let mut q = locked(&w);
    let n = node(&w, 1);
    let path = std::env::temp_dir().join(format!("pukaar-ops-cover-{}.png", showcase::new_id()));
    let png = [&b"\x89PNG\r\n\x1a\n"[..], &[3; 16]].concat();
    std::fs::write(&path, &png).unwrap();
    let job = |q: &Queue, id: u64| {
        q.entries
            .iter()
            .find(|e| e.id == id)
            .map(|e| (e.intent.clone(), e.blobs.clone()))
            .unwrap()
    };
    let bad = json!({ "name": "Tap", "cover_path": "/no/such/cover.png" }).to_string();
    assert!(showcase_save(&n, &mut q, &bad, NOW)
        .unwrap_err()
        .starts_with("No image file at"));
    let add =
        json!({ "name": "Tap", "repo": "asha/tap", "cover_path": path.display().to_string() })
            .to_string();
    let id = showcase_save(&n, &mut q, &add, NOW).unwrap();
    let (
        Intent::PublishShowcase {
            projects, fetch, ..
        },
        blobs,
    ) = job(&q, id)
    else {
        panic!()
    };
    let (p, img) = (&projects[0], projects[0].image.clone().unwrap());
    assert_eq!(
        (
            p.cover_custom,
            img.cid.as_str(),
            img.sha256.clone(),
            fetch.len()
        ),
        (true, "", hex::encode(crate::event::sha256(&png)), 1),
        "GitHub is still read for the text"
    );
    assert_eq!(blobs, vec![Blob::new(png.clone())]);
    // An edit that does not touch the cover (or the repository) keeps it, with its bytes, and does not ask GitHub.
    let edit = json!({ "id": p.id, "name": "Tap 2", "repo": "asha/tap" }).to_string();
    let id = showcase_save(&n, &mut q, &edit, NOW).unwrap();
    let (Intent::PublishShowcase { projects, .. }, blobs) = job(&q, id) else {
        panic!()
    };
    assert_eq!(
        (
            projects[0].name.as_str(),
            projects[0].image.as_ref(),
            projects[0].cover_custom,
            blobs.len()
        ),
        ("Tap 2", Some(&img), true, 1)
    );
    // So does another repository: only the GitHub text goes.
    let moved = json!({ "id": p.id, "name": "Tap 2", "repo": "asha/tap2" }).to_string();
    let id = showcase_save(&n, &mut q, &moved, NOW).unwrap();
    let (Intent::PublishShowcase { projects, .. }, _) = job(&q, id) else {
        panic!()
    };
    assert_eq!(
        (projects[0].image.as_ref(), projects[0].cover_custom),
        (Some(&img), true)
    );
    // "Use the GitHub card instead": the picked cover goes and GitHub is asked again.
    let card = json!({ "id": p.id, "name": "Tap 2", "repo": "asha/tap2", "github_cover": true })
        .to_string();
    let id = showcase_save(&n, &mut q, &card, NOW).unwrap();
    let (
        Intent::PublishShowcase {
            projects, fetch, ..
        },
        blobs,
    ) = job(&q, id)
    else {
        panic!()
    };
    assert_eq!(
        (
            projects[0].image.is_none(),
            projects[0].cover_custom,
            fetch,
            blobs.len()
        ),
        (true, false, vec![p.id.clone()], 0)
    );
    std::fs::remove_file(&path).unwrap();
}

#[test]
fn the_name_typed_at_creation_is_ours_before_the_profile_is_read_back() {
    let w = World::new();
    let g = writes::genesis(r#"{"Genesis":{"name":"Dhun","admin_name":" Asha ","categories":["water"],"locations":[{"code":"W-01","label":"Tap","group":"Water"}],"sla_ack_h":24,"sla_fix_h":72,"max_open_per_author":5}}"#).unwrap();
    let ns = new_community(&key(1), &g).unwrap();
    let n = Node::join(key(1), ns.community_id);
    let id = create_community(&n, &mut locked(&w), ns, &g.admin_name, NOW);
    assert_eq!(n.names.get(&pk(1)), None, "nothing read back yet");
    assert_eq!(my_name(&n, &locked(&w)).as_deref(), Some("Asha"));
    // A name read back wins; a profile write that failed for good gives no name.
    let mut n = n;
    n.names.insert(pk(1), "Asha R".into());
    assert_eq!(my_name(&n, &locked(&w)).as_deref(), Some("Asha R"));
    n.names.clear();
    for e in locked(&w).entries.iter_mut().filter(|e| e.id != id) {
        e.state = St::Rejected;
    }
    assert_eq!(my_name(&n, &locked(&w)), None);
}

#[test]
fn the_people_page_shows_our_queued_name_and_nobody_elses() {
    let w = World::new();
    w.put_member(&w.member(2, Role::Resident));
    w.put_member(&w.member(3, Role::Steward));
    let rows = |n: &Node| {
        let mut v: Value = serde_json::from_str(&n.community_info_json()).unwrap();
        my_rows(n, &locked(&w), &mut v);
        let pick = |list: &str, k: u8| {
            let r = v[list]
                .as_array()
                .unwrap()
                .iter()
                .find(|r| r["key"] == hexk(k))
                .unwrap();
            (r["name"].clone(), r["name_signed_by_admin"].clone())
        };
        (
            pick("members", 1),
            pick("super_admins", 1),
            pick("members", 2),
            pick("members", 3),
        )
    };
    let (none, unsigned) = (Value::Null, json!(false));
    let blank = (none.clone(), unsigned.clone());
    let n1 = node(&w, 1);
    // No name read back and none queued: "No name yet" stays true.
    assert_eq!(
        rows(&n1),
        (blank.clone(), blank.clone(), blank.clone(), blank.clone())
    );
    // The creator's own name counts as signed by an admin (O5), in both lists; the others stay as they were.
    set_profile(&n1, &mut locked(&w), "Ravi", &About::default(), NOW).unwrap();
    let ravi = (json!("Ravi"), json!(true));
    assert_eq!(
        rows(&n1),
        (ravi.clone(), ravi, blank.clone(), blank.clone())
    );
    // A steward's queued name never shows: only an admin signs it.
    assert_eq!(rows(&node(&w, 3)).3, blank);
}
