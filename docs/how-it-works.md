# How Pukaar works

The life of a fault, the signed event log, sync, checkpoints, the architecture and the on-chain program, for readers who want to pull the thread. [Back to the README](../README.md).

This page is for residents, stewards and curious developers. You will learn how a report moves from open to resolved, how devices agree without a server, and what the chain adds. If you are new, start with the first sections. The later sections are for developers. For who can see and change what, see [Security](security.md#who-can-see-and-change-what).

If you only read one thing: every member signs their own actions into a log that only grows. Every device builds the same board from those logs. The reporter, or two other residents, must confirm a fix before it counts. A small checkpoint on LEZ lets anyone spot a rewritten past.

## Key terms

| Term | Meaning |
|---|---|
| Event | One signed action, such as a report or a confirm |
| Log | One member's chain of events that only grows |
| Checkpoint | A signed summary fingerprint of every log |
| Anchor | Record a checkpoint on LEZ |
| LEZ | Logos Execution Zone, the chain Pukaar uses |
| Delivery | Logos peer-to-peer messaging between devices |
| Storage | Logos Storage, which shares files between devices |
| CID | The address of a file in Storage. It comes from the content of the file |
| Member record | A record on LEZ that holds one member's role and keys |
| PDA | An account on LEZ whose address comes from a seed, so anyone can compute it |
| Fork | One identity signs two events at one position |
| Lamport clock | A counter that orders events without wall time |
| Reducer | Code that turns events into the current board |

## A fault's life

In plain terms: someone files a report and a steward works on it. The people who raised it then decide if it is truly fixed.

Picture a tap that drips in the shared washroom of a camp.

1. A resident files a report with a place from the community's list, the kind of problem and a line of description. It lands on the Issue Tracker as open.
2. A steward acknowledges it and posts an update with the next step and an ETA. A card that misses its target turns red, so a stalled report is visible to everyone.
3. The steward replaces the washer and claims the fix. The claim must say what was done. The card moves to "Fix claimed, awaiting confirmation". A claim that nobody confirms for 48 hours is flagged for follow-up.
4. The reporter checks the tap. If it is dry, the reporter confirms and the report is resolved. If it is still dripping, the reporter reopens it with a reason. Two other residents can also confirm. The steward who claimed the fix never can.
5. Each step is a signed event in its author's own log. Nothing is deleted, so the whole story stays in the history.

The same life as a state diagram:

```
 report ─▶ OPEN ─acknowledge─▶ ACKNOWLEDGED ─update─▶ IN_PROGRESS ⟲ update
             │                                              │
             └───────── claim_resolved (needs a note) ──────┴─▶ AWAITING_CONFIRMATION
                                                                     │
                     confirm: the reporter, or 2 residents, never the claimant
                                                                     ▼
                                                            CONFIRMED_RESOLVED

 OPEN, ACKNOWLEDGED or IN_PROGRESS ── close_wontfix (needs a reason) ──▶ CLOSED_WONTFIX
 any state that is not final ─────────────── mark_duplicate ───────────▶ DUPLICATE

 update (needs a note) also goes from OPEN to IN_PROGRESS.
 reopen (needs a reason): the reporter, or 2 residents. It goes from AWAITING_CONFIRMATION,
 CONFIRMED_RESOLVED, CLOSED_WONTFIX or DUPLICATE to OPEN.
```

Only stewards, admins and super admins can acknowledge, update, claim, close or mark a duplicate. Any member can comment. The table in [Security](security.md#who-can-see-and-change-what) lists every action by role.

## One fault, end to end

This diagram follows one fault from the report to a checkpoint on LEZ. Every arrow into the Delivery channel is one signed event. Every device that hears it checks the signature and the author's role, then updates its own board.

```mermaid
sequenceDiagram
    participant R as Reporter
    participant D as Delivery community channel
    participant S as Steward
    participant L as LEZ
    R->>D: report, a signed event
    D->>S: report
    Note over S: The core checks the author's role on LEZ, then updates the board
    S->>D: acknowledge, then update with next step and ETA
    S->>D: claim_resolved, with a note
    D->>R: claim_resolved
    Note over R: The board shows Fix claimed, awaiting confirmation
    R->>D: confirm
    D->>S: confirm
    Note over R,S: Every device now shows Resolved
    R->>L: anchor, one root over all log heads
    Note over L: One checkpoint record for this community and root
```

Three details matter here.

- Every minute, each device sends its heads. A device that was offline hears what it missed from a peer that holds the events. See [Events, order and sync](#events-order-and-sync).
- Any approved member can anchor, not only the reporter. The reporter is shown here as one example.
- The anchor is one write to LEZ. The report and its steps never go on the chain.

## Events, order and sync

Each member signs their own actions into a log that only grows. The logs sync peer to peer, and every device computes the same board from them. Each question below opens a block with the details.

<details>
<summary>What is an event?</summary>

Each action is an ed25519-signed, postcard-encoded envelope under the domain `logos:pukaar:2\0`. The bytes are the 64-byte signature, then the domain, then the fields. The fields come in this order: `v` (always 2), `community`, `author`, `seq`, `prev`, `lamport`, `ts`, `chain_block`, `author_account` and `body`. The `prev` field is the id of the author's last event. The event id is the SHA-256 of everything after the signature.

The body is one of ten kinds: Report, Acknowledge, Update, ClaimResolved, Confirm, Reopen, CloseWontfix, MarkDuplicate, Comment and Checkpoint.

`ts` is the author's wall clock and is for display only. `chain_block` is the newest LEZ block that the author knew. The reducer does not use it for roles today. `author_account` is the author's LEZ account.

The decoder is strict. An event is at most 4 KiB, and trailing bytes are rejected. The decoder checks the signature before it reads the body. Every text field is at most 500 bytes. The sender and the receiver both enforce that cap.

</details>

<details>
<summary>How does every device agree on the order?</summary>

Events apply in `(lamport, author, id)` order, so every replica computes the same board no matter what order messages arrive in. A property test replays 60 random histories in 20 shuffled delivery orders each and checks that the final states are identical. The test uses a fixed set of roles and generates only issue events (reports, steps and comments). It does not cover checkpoint events or role changes on the chain.

</details>

<details>
<summary>How do events travel?</summary>

Live events go over `delivery_module` Reliable Channels. The channel id is the community id in hex. The content topic is `/pukaar/2/community-<community_hex>/proto`. Pukaar starts Delivery in Edge mode on the `logos.dev` preset. The same channel also carries heads, join requests, profile announces, chat addresses, meeting messages and file chunks.

Catch-up is heads-based anti-entropy. It does not rely on Delivery store queries, which are best effort. Every 60 s, each node sends its heads: the newest seq of each author. A node that holds newer events sends them again. Every node resends its own missing events. Admins and three elected members also resend other people's events. A node answers at most one heads message every 10 s, and one resend carries at most 200 events. If Delivery is down, the messages wait in an outbox and go out when it returns.

</details>

<details>
<summary>What happens when a log forks?</summary>

If one identity ever signs two different events at the same position (one person on two devices, or a cheat), every replica keeps the same branch. At each position, the event with the lowest id wins. It must build on the winner before it and have a higher Lamport clock. The losing branch is kept and saved as evidence, never applied, and the board shows a fork warning. A replica holds at most 4 events per `(author, seq)`, the winner included.

</details>

<details>
<summary>How do checkpoints fix the history?</summary>

A checkpoint is a Merkle root (RFC 6962 style) over every author's chain head. A leaf holds the author, the seq and the event id. An odd node is promoted, not copied. Any approved member can anchor the root with one `anchor` call on LEZ. The program stores the community id, the root, the event count and the signer's Pukaar key, in one record for each community and root. Anyone can recompute the root from their own replica and compare. To see how, read the [on-chain component](#on-chain-component-pukaar_communities) and [Verifying an anchor yourself](security.md#verifying-an-anchor-yourself).

The core can also sign a checkpoint under `logos:pukaar:cp:1\0`, but the app does not put that signature on the chain. The signature fields of the record are zero. A Checkpoint event can also carry a LEZ reference in the log. In v0.4.2 the Anchor now button writes to LEZ only and publishes no Checkpoint event.

</details>

<details>
<summary>Where do roles live?</summary>

Since v0.4.0, members and roles are not events. They are records on LEZ: one Community record for each community, and one Member record for each member. The log holds only the ten event kinds above.

To judge an event, a device finds the Member record at the event's `author_account`. That record must hold the same Pukaar key as `author`. If it does not, the author has no role. The newest role on LEZ counts for every event, old and new. So a promotion also changes how old events count.

An event from someone who is not an active member is kept but rejected, with the reason "not an approved member". A removed member's old events are rejected the same way. A device reads LEZ at most once every 10 s.

Admin notices are not in v0.4.2. They changed an admin's role on a set date in earlier versions. The core methods for them now return an error.

</details>

## Architecture

In plain terms: the screen holds no rules. A Rust core holds them. It talks to peers over Delivery, keeps files in Storage, reads and writes records on LEZ, and hands chat to `chat_module`.

```mermaid
flowchart LR
    subgraph device["Your device, inside Logos Basecamp"]
        ui["pukaar_ui<br/>QML pages"]
        core["pukaar_core<br/>Rust module"]
        logic["pukaar_logic<br/>all the rules"]
        ui -- "JSON calls, every 2 s" --> core
        core --> logic
    end
    peers["Other members' devices"]
    storage["Logos Storage<br/>community files, profiles, backups"]
    chat["chat_module<br/>private chat"]
    lez["LEZ<br/>pukaar_communities program"]
    core <-- "Delivery: signed events" --> peers
    core <-- "files by CID" --> storage
    core --> chat
    core <-- "reads roles, writes records" --> lez
```

The UI calls `logos.callModuleAsync`. When the host has no `logos.callModuleAsync`, the UI falls back to the blocking `logos.callModule`.

All the logic lives in `pukaar_logic`, a plain Rust crate that you can test with `cargo test` and no Nix. The module crate only moves bytes between the `Node`, the disk, Delivery, Storage and the LEZ wallet. Structured data crosses the module boundary as JSON strings. When a call fails, it returns a string that starts with `error: `. When the rules make an event inert, the string starts with `rejected: `.

### Where each piece of data lives

| Data | Where it lives | How a reader checks it |
|---|---|---|
| Reports, steps, comments | Each member's device, sent over the Delivery community channel | The signature and the hash chain of each author |
| Members, roles, super admins | Community and Member records on LEZ | The program rules |
| Community settings and places | `details.json` and `places.json` in Storage. LEZ holds the CID and the SHA-256 | The SHA-256 on LEZ |
| Profiles, showcase and keyring | Storage, encrypted. LEZ holds a pointer to each profile and to the keyring | The SHA-256 on LEZ, or the author's signature |
| Meeting backup | Storage, encrypted. LEZ holds one pointer for each member | The SHA-256 on LEZ |
| Private chat | `chat_module` | Not checked by Pukaar |
| Checkpoints | `CheckpointRecord` on LEZ | You recompute the root |

### Path to purpose

| Path | What it does |
|---|---|
| `modules/pukaar_ui/Main.qml` | Every page of the app, in QML. It holds no rules |
| `modules/pukaar_core/rust-lib/src/lib.rs` | The module API as a Rust trait, and the glue to Delivery. It sorts each incoming wire message |
| `modules/pukaar_core/rust-lib/src/chat.rs`, `storage.rs`, `wallet.rs` | The bridges to `chat_module`, `storage_module` and the LEZ wallet. The wallet keeps its key in memory only |
| `modules/pukaar_core/rust-lib/logic/src/event.rs`, `store.rs`, `reducer.rs` | The signed envelope, the per-author chains with fork handling, and the board rules |
| `modules/pukaar_core/rust-lib/logic/src/sync.rs`, `checkpoint.rs` | The wire messages and anti-entropy, and the Merkle root |
| `modules/pukaar_core/rust-lib/logic/src/node.rs`, `persist.rs`, `identity.rs` | One participant, the replica on disk, and the password-sealed identity backup |
| `modules/pukaar_core/rust-lib/logic/src/chain.rs`, `rpc.rs`, `writes.rs`, `queue.rs`, `ops.rs` | LEZ reads, the instruction builders, the write queue and the checks before a write |
| `modules/pukaar_core/rust-lib/logic/src/fetch.rs`, `profile.rs`, `showcase.rs` | Storage fetches, and the encrypted profile, keyring and showcase files |
| `modules/pukaar_core/rust-lib/logic/src/meet.rs`, `chatbook.rs`, `joinreq.rs`, `lezkey.rs` | Meetings, chat addresses, the join request, and the LEZ key and sealed boxes |
| `modules/pukaar_core/rust-lib/logic/tests/` and `fuzz/` | Integration tests, and the `cargo-fuzz` target for the decoder |
| `programs/pukaar_communities/rules/` | The program rules as plain Rust. The program and the app share this crate |
| `programs/pukaar_communities/guest/` | A thin adapter that runs the rules as a program on LEZ |
| `programs/pukaar_communities/runner/` and `tests/` | A command-line client for the program, and the local and testnet test scripts |
| `programs/pukaar_registry/` | The first program, with one anchor instruction. The app does not call it |

> Why it is built this way
>
> - Each member signs their own log, so no server and no leader decides the order. A fixed sort order gives every device the same board.
> - The rules sit in one plain Rust crate. You can test them fast, and the screen cannot bend them.
> - LEZ holds only small records: roles, pointers and checkpoints. Reports stay off the chain, so they cost no fee and are not on a public ledger.
> - Roles live on LEZ so that every device gets one shared answer to "who is a member". The cost is that a device needs chain reads, and that a revoke changes how old events count.
> - Larger files go to Storage. LEZ keeps the SHA-256 of each file, so a reader can check that a file is the right one.

## On-chain component: `pukaar_communities`

In plain terms: the chain stores who is a member and what role they hold. It also stores pointers to files, and one small record for each checkpoint. It never stores reports.

`pukaar_communities` is a program on LEZ. The rules are plain Rust in [`programs/pukaar_communities/rules/`](../programs/pukaar_communities/rules/src). A thin [guest adapter](../programs/pukaar_communities/guest/src/main.rs) runs them.

| Item | Value |
|---|---|
| Instructions | `anchor`, `create_community`, `set_details`, `set_places`, `set_keyring`, `approve_batch`, `set_role_batch`, `revoke_batch`, `set_profile_batch`, `super_admin_add`, `super_admin_remove`, `super_admin_transfer` and `set_backup` |
| Records (Borsh) | `Community`, `Member`, `CheckpointRecord` and `BackupPointer` |
| `Community` | The community id, the creator, at most two super admins, the CID and SHA-256 of `details.json`, `places.json` and the keyring, the key epoch and the member count |
| `Member` | The user's LEZ account, the Pukaar key, the role, the status, who granted it and when, the revocation with the SHA-256 of its reason, and the profile CID, SHA-256 and version |
| `CheckpointRecord` | `community_id`, `heads_root`, `n_events`, `signer_pk`, `sig_r` and `sig_s` (168 bytes) |
| PDA seeds | Each seed is `sha256(domain ‖ parts)`. Community: `pukaar/site/v1` and the community id. Member: `pukaar/member/v1`, the community id and the user account. Checkpoint: `pukaar/cp/v1`, the community id and the root. Backup: `pukaar/backup/v1`, the community id and the user account |
| Community id | `sha256("pukaar/site-id/v1" ‖ creator ‖ salt)` |
| Anchor rule | The signer must be an active member of the community. `signer_pk` must be that member's Pukaar key. The two signature fields stay zero in anchors that the app writes |
| Replay and DoS | Anchoring the same root again fails. Each root has its own account, so a junk anchor cannot block an honest one |
| Time | Each call claims a time. The program checks it against the chain clock: not ahead, and at most 15 minutes behind |
| Chained calls | The program refuses a call from another program |
| Client | The app builds and signs each transaction with the LEZ wallet crate (v0.4.1). The `runner` tool does the same for tests |
| Zone gate | Every signature is bound to a zone, the id of one chain. The app pins the zone of the LEZ v0.4.1 testnet (`PUKAAR_ZONE_ID` overrides it). It asks the node for its zone once. If the zone differs, the app refuses every read and every write |
| Program gate | The program ID in the app is empty until the v0.4.1 deploy happens. While it is empty, the app reads and writes nothing on the chain. It shows: "the Pukaar program is not deployed on this chain yet". `PUKAAR_PROGRAM_ID` overrides it |
| Cost | Fees are in lepta, and 1 LEZ is 10^9 lepta. A typical write costs about 0.0006 to 0.0012 LEZ. An anchor costs about 0.00068 LEZ. A batch of 3 members costs about 0.0017 LEZ. A write that the program refuses still pays the full gas that it declared, about 0.0045 LEZ at the 500,000 gas limit. The app sends members, roles and profiles in batches of 5, which fits the gas limit with margin. The team derived that limit from measured fees and did not measure a batch of 5 itself. The app needs a balance of at least 0.0046 LEZ before it sends a write. It warns under 0.0106 LEZ. The team measured these numbers on a local v0.4.1 sequencer in Dec 2026. The base fee of the public testnet can differ |

The older program `pukaar_registry` is legacy. It runs on a localnet only, it is pinned to LEZ v0.1.2, and the team did not migrate it to v0.4. The app never calls it. [`programs/pukaar_registry/README.md`](../programs/pukaar_registry/README.md) is the `logos-scaffold` template guide. [`programs/pukaar_registry/ANCHOR.md`](../programs/pukaar_registry/ANCHOR.md) is the record of its localnet deployment and first anchor.

## Deployments

| Network | Program | Program ID | Status |
|---|---|---|---|
| LEZ testnet (v0.4.1) | `pukaar_communities` | None yet | **Not deployed on LEZ v0.4.1 yet.** The app targets `https://testnet.lez.logos.co` by default and has no program ID set. `PUKAAR_PROGRAM_ID` and `PUKAAR_LEZ_RPC` override them. The program passes its 36 checks on a local v0.4.1 sequencer (`programs/pukaar_communities/tests/local.sh --fast`). See [Migrating to LEZ v0.4.1](developing.md#migrating-to-lez-v041) |
| LEZ testnet (v0.3.1, gone) | `pukaar_communities` | `Gs1EWbwJKSBGRBiR7xasYtkrfCyUGJ52Vx4ASsDLooVK` | History only. The testnet was upgraded and reset, and this program no longer exists on chain. The old community, members and balances are gone. A run of `programs/pukaar_communities/tests/testnet.sh` on 26 Oct 2026 passed all 12 steps on v0.3.1, including an anchor |
| LEZ localnet (`logos-scaffold`, `RISC0_DEV_MODE=1`, LEZ v0.1.2) | `pukaar_registry` (legacy) | `23365d872303f303c7ca56cdfbca1356e38911facd08b37bdefe5e9eb9490890` | Deployed once. First anchor tx `9cca68dd…d5b6`, record PDA `Fy4ehfAjFJvrZgWnPu5fGC2bLRgbbpp3at4CjL9e35Yu` ([full record and `spel inspect` output](../programs/pukaar_registry/ANCHOR.md)). The app does not call it |
| Mainnet | `pukaar_communities` | To be added in later version | To be added in later version |

> Localnet is not permanent. Its chain state is discarded when the local sequencer stops. The hosted LEZ testnet was reset around 8 Sept 2026 and again in its upgrade to v0.4. So a testnet anchor is only as permanent as the testnet.
