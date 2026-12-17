# Roadmap

What shipped in earlier releases and what comes next. [Back to the README](../README.md).

Where we are now: the latest release is v0.4.2, and Pukaar is a pilot. This page is for residents, stewards, admins and evaluators. It shows what has shipped and what is planned.

Each item says what it is, why it matters and its status. The statuses are shipped, next and later. Later items are plans, not promises. We give no dates.

<details>
<summary>Earlier releases</summary>

- L1 (done in v0.1.0): the full report → claim → confirm loop between instances over Logos Delivery, running inside Basecamp, with signed portable `.lgx` packages.
- v0.1.1: guided community setup, edit and remove locations, a change log, service rules as form fields, deterministic fork resolution.
- v0.2.0: UI revamp: light and dark themes, a collapsible sidebar, redesigned board, cards and issue pane (with a "Why it isn't closed yet" card), a board history window with a History page, and Hindi user content.
- v0.2.1: fix: calls no longer hang for 20 s when Logos Delivery is unreachable (5 s Delivery timeouts plus a 10 s back-off), and clearer error text when the core does not answer.
- v0.2.2: fix: sync works again (Pukaar turns off Delivery's SDS causal-history wait), moved to the `logos.dev` network, recovery after a Delivery restart, and names an admin gives residents now show on both sides.
- v0.2.3: navigation built from the role, a Profile page, an admin Community page with a full place change log, a Proof page with the last-anchor status, issue pane actions above the timeline, confirm steps and reasons for disabled buttons, and revocations that say who removed whom, when and why.
- v0.2.4: every member sees People (roles, pseudonyms and who was removed, when and why) and Places (status, open issues and a searchable change log). Admin controls stay admin only. Packages now carry their real version (they all said 0.1.0 before), and CI fails when a release tag and the package version disagree.
- v0.3.0: History and Places (with its change log) are tables, and reasons are asked in confirm steps. Integrity left the sidebar: a status strip on History opens it, and the Board shows a red banner only on an anchor mismatch. Super admins (at most two, with transfer) are the only ones who grant or change admins. Admin notice periods were added in this version. They are not in v0.4.2. Breaking: v0.3.0 adds new event types, so every member must update. v0.2.4 apps cannot read the new events.
- v0.4.0: chain port, profiles, meetings and backup, private chat with groups and unread dots, a notices panel and an install page. Members and roles moved from events to records on LEZ.
- v0.4.1 and v0.4.2: see the [releases](https://github.com/adysingh5711/pukaar/releases).

</details>

## Shipped

The earlier releases above are shipped. The report, claim and confirm loop, signed packages, roles, History, People, Places, private chat, meetings and the identity backup all work in v0.4.2. The **Anchor now** button on the Integrity page writes a checkpoint to LEZ. The app now targets LEZ v0.4.1 (Testnet v0.4). A scripted run of the testnet test passed on 26 Oct 2026, including an anchor, but that run was on LEZ v0.3.1. The v0.4.1 port is done, and the program passes its checks on a local v0.4.1 chain. The deploy to the v0.4.1 testnet is still pending, so the chain features show "not deployed" until then. A testnet can be reset, so an anchor lasts only as long as the testnet. There is no mainnet program yet. See [Deployments](how-it-works.md#deployments).

## Next: L1+, stronger proof of history

Status: next.

| Item | What it is | Why it matters | Status |
|---|---|---|---|
| Identity active on another device | A warning when the same identity is in use on a second device | Two devices that sign with one key can fork a member's log | Next |
| Heads messages that carry head ids | Sync messages that list head ids, so anti-entropy also repairs equal-length forks | A fork of equal length is not repaired today | Next |

## Later: L2, use without internet and richer evidence

Status: later.

| Item | What it is | Why it matters | Status |
|---|---|---|---|
| LAN relay | A relay that carries messages inside a local network | A community with no internet cannot sync today | Later |
| Password-sealed key file | Encrypt the key file on disk with a password | The key file is not encrypted today. A password-protected export from the Profile page exists | Later |
| Community-health view | A view at category level, with no ranking of people | Stewards see patterns without naming anyone | Later |
| Export and verify bundles | Export a bundle of a community history and check it elsewhere | An outsider can verify the history without the app | Later |
| Evidence photos on Logos Storage | Photos on Logos Storage with EXIF data stripped | A report can carry proof without leaking where the photo was taken | Later |
| UI tests beyond the screenshot harness | Tests that drive the UI, not only screenshots | A UI change is checked by more than a picture | Later |
| Steward guide in Hindi and English | A written guide for stewards in two languages | Stewards can learn the app in their own language | Later |

## Later: L3, anonymous reports and shared admin power

Status: later.

| Item | What it is | Why it matters | Status |
|---|---|---|---|
| Anonymous reporting lane with an RLN rate limit | A way to report without a name, limited by an RLN membership | Pukaar does not hide who you are today | Later |
| Phone path | A way to take part from a phone | Not every member has a laptop | Later |
| 2-of-3 admin grants | Two of three admins must agree to grant admin power | No single admin can grant power alone | Later |

## Known limits and their roadmap items

Each Known limit in the [README](../README.md#known-limits) has its matching item below, where one exists.

| Known limit | Roadmap item |
|---|---|
| Pukaar cannot know whether the fault was fixed in the real world | No plan yet. Evidence photos (L2) help a reader judge a fix |
| Pukaar does not hide who you are or your network address | Anonymous reporting lane (L3). It does not mention the network address |
| The app targets the LEZ v0.4.1 testnet, where the program is not deployed yet, and a testnet can be reset. There is no mainnet program yet | No plan yet |
| The Integrity page does not compare the on-chain root with your device | No plan yet. Use `runner get-checkpoint`, see [Security](security.md#verifying-an-anchor-yourself). Export and verify bundles (L2) would let an outsider check a history |
| Events are signed, not encrypted | No plan yet |
| Roles live on LEZ, so a device needs chain reads, and a revoke changes how old events count | No plan yet |
| Basecamp does not enforce package signatures | No plan yet. It depends on Basecamp |
| The key file on disk is not encrypted | Password-sealed key file (L2) |
| No security audit yet | No plan yet |
| A community with no internet cannot sync | LAN relay (L2) |
| Intel Macs and Windows are not supported | No plan yet |

Dates and milestones beyond L1: to be added in later version.
