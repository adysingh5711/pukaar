# Security

This page covers the threat model, who can see and change what, and what still leaks. It also covers key storage, release signing, vulnerability reports and how to check an anchor yourself. [Back to the README](../README.md).

This page is for residents, stewards and developers who want to know what Pukaar protects and what it does not. You will learn the main attacks and their defenses, who can read and change each kind of data, and how to inspect an anchor yourself. For how the pieces fit, see [How it works](how-it-works.md).

If you only read one thing: Pukaar proves who said what and that history was not quietly rewritten. It does not prove that a problem was physically fixed. Events are signed but not encrypted. It is a pilot with no audit yet.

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
| Community channel | The Delivery channel of one community. Its name comes from the public community id |
| Fork | One identity signs two events at one position |
| Lamport clock | A counter that orders events without wall time |
| Reducer | Code that turns events into the current board |

## Threat model and claims

| Attack | Mitigation |
|---|---|
| Deleting an embarrassing report | There is no server and no delete event. Every member holds a copy. A checkpoint on LEZ lets anyone spot a missing event. See [What an admin can still change](#what-an-admin-can-still-change) for the one way an event stops counting |
| Closing a ticket that is not fixed | A claim is not a resolution. The reporter, or two residents, must confirm it. The steward who claimed the fix never can. The reporter can reopen a claimed, resolved or closed report with a reason |
| Backdating an acknowledgement | `ts` is for display only. Order comes from the hash chain and the Lamport clock. A checkpoint on LEZ shows that the events it covers existed by the time of that block |
| Rewriting history (equivocation) | Each author has a hash chain. Two events at one `(author, seq)` form a fork proof that is kept as evidence and flagged on the board. Every replica keeps the same branch (the lowest id wins), so boards still converge |
| One identity used on two devices | Treated like a fork. Both versions are kept, one wins everywhere, and the board shows a fork warning. A restored identity cannot publish until its own history has synced back. The user can skip that wait after 10 minutes |
| Posing as a member | Each event names the author's LEZ account. The Member record there must hold the author's Pukaar key. The board ignores any other event |
| Changing the list of places | Only an admin can change it. Each change is a write to LEZ with a new file CID and SHA-256. A place with open reports cannot be retired. A place that never had a report can be removed. Removal hides the place at once, the same as retire. It has no waiting period. Signed events stay |
| Spam | The reducer caps open reports for each key. The community settings hold the cap, which is set when the community is created. An admin can also revoke a member. A stranger's events are stored on each device but the board rejects them |
| Malformed input | A strict decoder with size limits. It checks the signature before it reads the body. A `cargo-fuzz` target for the decoder runs for 60 s in CI |
| Junk on-chain checkpoints | Only an active member of the community can anchor, and the signer key must be that member's key. Each (community, root) has its own account, so junk cannot block an honest anchor. The program does not check a root against any history, so you verify it off chain |
| Flooding the channel | A node answers at most one heads message every 10 s. One resend carries at most 200 events. Only admins and 3 elected members resend other people's events. Heads messages are not signed, so a lie only changes what gets resent |

What Pukaar does not claim:

- That a problem was physically fixed. It records only who said so.
- Anonymity against someone who knows the community.
- Network-level unlinkability.
- Resistance to an admin who controls every device.
- That the chain makes the inputs honest.
- That an admin cannot change how old events count. See below.

The [Roadmap](roadmap.md#known-limits-and-their-roadmap-items) lists each known limit with its planned item.

## Who can see and change what

Every table here comes from the event format, the program rules and the file formats in the code. Four kinds of storage are in play. Events go over the Delivery community channel. Roles and pointers sit in records on LEZ. Files sit in Storage. Chat sits in `chat_module`.

### What each role can change

An active member is a person whom an admin approved on LEZ. The role comes from the Member record on LEZ.

| Action | Resident | Steward | Admin | Super admin |
|---|---|---|---|---|
| Report a fault, comment on a report | Yes | Yes | Yes | Yes |
| Acknowledge, update, claim a fix, close without a fix, mark a duplicate | No | Yes | Yes | Yes |
| Confirm or reopen a claimed fix | Yes. The reporter alone settles it, or two residents together | Only on their own report, and never on a fix they claimed | Same as a steward | Same as a steward |
| Anchor a checkpoint, back up meetings, chat, meet, add showcase projects | Yes | Yes | Yes | Yes |
| Approve a join request | No | No | Yes, as a resident or a steward | Yes, also as an admin |
| Reject a join request | No | No | Yes | Yes |
| Change a role, or remove a member | No | No | Residents and stewards | Also admins. Never a super admin |
| Add, retire, restore or edit a place. Change the community settings | No | No | Yes | Yes |
| Add, remove or hand over a super admin | No | No | No | Yes. A community has at most two |

Nobody edits or deletes an event after it is signed. Only the author can sign a new event with their own key.

### What an outsider can do

An outsider is anyone who is not an active member.

| Action | Result |
|---|---|
| Send events on the community channel | Every device stores them. The reducer rejects them with "not an approved member". They never change the board |
| Send a join request | An admin sees it and can approve it with a write to LEZ, or reject it. The request is signed with both keys of the sender |
| Write to the program on LEZ | The program refuses a role or anchor call from anyone who is not an active member. The sender still pays the fee |
| Create a new community of their own | Allowed for anyone with a funded LEZ account. The creator becomes the first admin and super admin of that new community |

### Who can see what

| Data | Where it sits | Members | An outsider |
|---|---|---|---|
| Reports, steps, comments, checkpoint events | Each device, and the community channel on Delivery | Read | Can read after they join the community channel with the community id. Events are signed, not encrypted |
| Roster: LEZ accounts, Pukaar keys, roles, who granted a role and when, removed or not | Community and Member records on LEZ | Read | Read. LEZ is public |
| Community name, categories, response times, places, and the text of each removal reason | `details.json` and `places.json` in Storage. They are not encrypted | Read | Read, if they fetch the files with the CIDs that LEZ holds |
| Profile: name, bio, experience, links | `profile.json` in Storage, encrypted. Each file has a key that is wrapped for the community key. A first profile is also wrapped for each admin | Read. The "private" setting hides the bio and links only inside the app | Cannot read |
| Showcase projects | `showcase.json` in Storage, encrypted under the community key | Read | Cannot read the text. A cover image is a plain file |
| Private chat | `chat_module` | The people in the chat | Not handled by Pukaar |
| Meeting proposals and answers | The community channel, sealed for each receiver | The receiver | Cannot read. They can see that a sealed message was sent |
| Free or busy times | The community channel, signed but not sealed | Read, while you share them | Can read, while you share them |
| Meeting backup | Storage, encrypted with a key from your Pukaar key. LEZ holds one pointer | You | Cannot read. They can see the pointer, how many backups there were and when the last one was made |
| Checkpoints | `CheckpointRecord` on LEZ | Read | Read: the community id, the root, the event count and the signer's Pukaar key |
| Key file | The `key` file on your device | You | Not shared |

### What an admin can still change

An admin cannot edit or delete an event. Admins and super admins still hold these powers.

- A revoke removes a member. After that, every event by that member stops counting on every device. The events stay in the log, but the reducer rejects them. A report from that member leaves the board.
- A role change applies to old events as well. The reducer uses the newest role for every event.
- An admin can retire a place and can approve or reject join requests.
- Each revoke rotates the community key. The new keyring leaves out the removed member.
- Only a super admin gives or changes the admin role. Nobody else can revoke a super admin.

## What still leaks

- Events are signed, not encrypted. Anyone who joins the community channel can read every report, note and comment, with the author's key and LEZ account. The community id picks the channel, and the community id is public on LEZ and in invites.
- The roster is public on LEZ. It shows each member's LEZ account and Pukaar key, the role, who granted it, when, and whether the member was removed.
- `details.json` and `places.json` are plain files in Storage. They hold the community name, the places and the text of each removal reason. LEZ holds only a hash of each reason.
- Free or busy times are signed but not sealed. Anyone on the community channel can read them while you share them.
- Join requests, profile announces and chat addresses are signed but not sealed. They show LEZ accounts, Pukaar keys and file CIDs.
- The same seed makes your Pukaar key and your LEZ account. The Member record on LEZ links the two in public.
- The key file is not encrypted on disk. Anyone who copies it can sign as you and spend the funds of your LEZ account.
- The "private" profile setting is a promise by the app. Every member's device holds the community key, so the file is open to members.
- A removed member keeps the older community keys that they already held. Those keys open files that were sealed under them.
- Pukaar adds nothing at the network layer. The code has no proxy and no mixing. Delivery and Storage peers can see network addresses and when you send.
- The anchors and records on LEZ show that a community exists, how many members it has and how many events each checkpoint covered.
- A showcase fetch reads one GitHub repository from the author's device, so GitHub sees that request.

## Keys, release signing and reports

| Topic | Status |
|---|---|
| Security audit | To be added in later version |
| Bug bounty | To be added in later version |
| Release signing | Packages are signed with `lgx`. Publisher DID: `did:jwk:eyJjcnYiOiJFZDI1NTE5Iiwia3R5IjoiT0tQIiwieCI6IlpfZkxKcnVWR3UyYnBiR0VNMlhMTElmY2FzdTFycVkycHJZM1Z0cklRR28ifQ`. Verify with `lgx keyring add publisher "<DID>" --dir ./trusted-keys` then `lgx verify <file>.lgx --keyring-dir ./trusted-keys`. The official index ships `trustedSigners: []`, so Basecamp does not enforce signatures yet |
| Key storage at rest | The key file is the 32-byte seed, in the module data directory of the host. On macOS and Linux, Pukaar writes it with mode `0600`. It is not encrypted. The LEZ key comes from the same seed with HKDF-SHA256. The wallet keeps that key in memory only and never writes it to disk |
| Identity backup | The Profile page exports a backup that is sealed with a password of 8 characters or more. It uses Argon2id and XChaCha20-Poly1305. The output is one line that starts with `pukaar-id-1:` |
| Sealing the live key file | To be added in later version. See the [Roadmap](roadmap.md#known-limits-and-their-roadmap-items) |
| Reporting a vulnerability | Open a private [security advisory](https://github.com/adysingh5711/pukaar/security/advisories/new) on this repository |

## Verifying an anchor yourself

In plain terms: read the record from the chain and compare it with what your own device computes.

1. In Pukaar, open Integrity and click Compute checkpoint. Note the event count and the first 16 characters of the root.
2. Get the full root. The core call `checkpoint_now` returns it as `heads_root`.
3. Build the `runner` tool, point it at the network, and read the record.

```bash
cd programs/pukaar_communities/runner
cargo build --release
export LEE_WALLET_HOME_DIR=<a LEZ v0.4.1 wallet home that points at the network>
export PUKAAR_PROGRAM_ID=<the program ID of the v0.4.1 deploy>
export LEE_WALLET_PASSWORD=<the password of that wallet>
export PUKAAR_PAYER=<any funded public account>
target/release/runner get-checkpoint <COMMUNITY_ID_HEX> <HEADS_ROOT_HEX>
```

The tool prints `no record` if nobody anchored that root. Otherwise it prints the record. `heads_root` and `n_events` must equal the values that your own replica computes for that checkpoint. A mismatch means the anchored history and your history disagree. The tool prints the root as a list of byte values.

`signer_pk` must be the Pukaar key of a member. You can read the member with `runner get-member <COMMUNITY_ID_HEX> <USER>`. The two signature fields are zero in anchors that the app writes. LEZ checks the signer through the transaction itself, so there is no separate signature to verify.

You can also skip the tool. The record sits in a PDA. Its address is the base58 form of `sha256(prefix ‖ program id ‖ seed)`. The prefix is `/LEE/v0.2/AccountId/PDA/` padded with zero bytes to 32 bytes. The seed is `sha256("pukaar/cp/v1" ‖ community id ‖ heads root)`. Call `getAccount` on the sequencer's JSON-RPC with that address. The shard under the program id holds the 168-byte Borsh record.

The Integrity page reports the newest anchor that this device saw land, or that the community's log records. The app reads LEZ for roles, and to confirm its own anchor. It does not list anchors from other members, and it does not compare the on-chain root with your replica. So the page never says an anchor is verified. Only a read like the one above confirms what is on chain.

The `pukaar_communities` program is not deployed on LEZ v0.4.1 yet, so there is no anchor to read on the public testnet today. The old program ID from the v0.3.1 testnet no longer exists on chain. The legacy program `pukaar_registry` used `spel inspect`. The app does not use that program.
