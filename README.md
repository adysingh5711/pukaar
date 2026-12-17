<p align="center"><img src="public/brand/pukaar-logo-color.svg" alt="Pukaar" height="120"></p>

<h1 align="center">Pukaar</h1>

**Where the community speaks up and follows through.**

*Pukaar* (पुकार) means a call. Pukaar is a community app and tool for any shared place, such as a pop-up city, a camp, a building or a neighborhood. It holds reports, chat, meetings and a showcase of what members built. A steward can claim a fix, but it shows as done only after the reporter, or two other residents, confirm it. Every action is signed and synced between members, and no company server holds the only copy.

Pukaar is a [Logos Basecamp](https://github.com/logos-co/logos-basecamp) app. Members report faults and follow each one on an Issue Tracker. They also chat, meet and show what they built, all in the same app. Built for the Field Station civic reporting brief.

[![ci](https://github.com/adysingh5711/pukaar/actions/workflows/ci.yml/badge.svg)](https://github.com/adysingh5711/pukaar/actions/workflows/ci.yml)
![license](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-blue)
![status](https://img.shields.io/badge/status-pilot--ready%20v0.4.2-blue)
![Rust](https://img.shields.io/badge/rules-Rust-orange)
![Logos Basecamp](https://img.shields.io/badge/Logos%20Basecamp-0.3.1-6e56cf)
![LEZ](https://img.shields.io/badge/LEZ-testnet-lightgrey)

| At a glance | |
|---|---|
| Who it is for | Residents, stewards and admins of a small shared community. The sample community is Dhun Camp |
| What it replaces | The spreadsheet, group chat or paper log where whoever runs it decides what "resolved" means |
| What you can rely on | Nothing is ever deleted, and there is no server to run |
| How it syncs | Peer to peer over Logos Delivery. Every member holds a full copy. Anchors on the Logos Execution Zone (LEZ) fix the history |
| What it costs today | Nothing to run. See [What it costs](docs/install-and-run.md#what-it-costs) |
| Runs on | Logos Basecamp 0.3.1 or higher, on a Mac with Apple silicon or 64-bit Linux. A phone path is coming soon |
| What ran so far | The Dhun residency ran Pukaar with residents only. The step where a steward claims a fix was not tested with real staff |
| Latest release | [v0.4.2](https://github.com/adysingh5711/pukaar/releases/tag/v0.4.2): `.lgx` packages for Logos Basecamp 0.3.1 |
| Demo video | To be added |
| Presentation | [Pukaar pitch deck](https://docs.google.com/presentation/d/19eebWEUhVANoAD_MzOCBRh8Z33pJQrkYNy-2ZQiAiXE/edit?usp=sharing) |

[Try it](#try-it-in-basecamp) · [In short](#in-short) · [See it](#see-it) · [A fault's life](#a-faults-life) · [Who does what](#who-does-what) · [Who sees what](#who-sees-what) · [How it fits together](#how-it-fits-together) · [Known limits](#known-limits) · [Build and test](#build-and-test) · [Go deeper](#go-deeper)

## Try it in Basecamp

You need a Mac with Apple silicon, or 64-bit Linux (Intel, AMD or ARM), and Logos Basecamp 0.3.1. Intel Macs and Windows are not supported.

1. In Basecamp, open Package Manager and add this source:

   ```text
   https://raw.githubusercontent.com/adysingh5711/pukaar/main/public/install/logos-repo.json
   ```

2. Install the Pukaar core package first, then the Pukaar UI package. You can also download both `.lgx` files from the [latest release](https://github.com/adysingh5711/pukaar/releases/latest).
3. Open Pukaar. To start a community, click **Start a new community**. To join one, paste the community id under **Join** and read your fingerprint aloud so the admin can approve you.
4. Report a fault, and follow it on the Issue Tracker.

After you install a new version, quit Basecamp fully and start it again. The [install page](https://pukaar-logos.vercel.app/) has an overview, and the [v0.4.2 release page](https://github.com/adysingh5711/pukaar/releases/tag/v0.4.2) has the release notes. [Install and run](docs/install-and-run.md#run-pukaar-in-basecamp) has the network notes and the steps to run several profiles on one machine. The [Tutorial](docs/tutorial.md) walks through a whole fault.

### What to expect after install

- A new community opens on an empty Issue Tracker. It has no reports until someone files one.
- A joining member first sees **Waiting for community data**, which can take a minute. Then the member sees **Waiting for the admin to approve you** and the fingerprint.
- Members report, meet and message only after an admin approves them.
- Creating a community sends it to the chain. This can take a minute or two.
- If the sidebar says **offline**, check Basecamp's log for `Failed to send message`.

More notes are in [What to expect](docs/install-and-run.md#what-to-expect) and [If something goes wrong](docs/install-and-run.md#if-something-goes-wrong).

## In short

- One app for a shared place: reports, chat, meetings and a showcase of what members built.
- Residents report faults. Stewards and admins work on them.
- The reporter, or two other residents, must confirm a fix before the fault is resolved. The steward who claims the fix can never confirm it.
- Each member signs their own actions into a log that only grows. Nothing is deleted, and every device computes the same board from the same logs.
- Messages travel peer to peer over Logos Delivery. There is no server to run.
- A small program on LEZ records a checkpoint of the whole history. A rewrite shows as a fork, and the checkpoint no longer matches. Today this runs on a test chain only.
- Pukaar is a pilot. Read [Known limits](#known-limits) before you rely on it.

## See it

<details open>
<summary>Dark theme</summary>

<table>
  <tr>
    <td align="center"><a href="public/images/01-board-dark.png"><img src="public/images/01-board-dark.png" alt="The Issue Tracker with four columns of reports, dark theme" width="280"></a><br>Issue Tracker</td>
    <td align="center"><a href="public/images/02-why-not-closed-yet-dark.png"><img src="public/images/02-why-not-closed-yet-dark.png" alt="A new report with the three steps to closure, dark theme" width="280"></a><br>Why not closed yet</td>
    <td align="center"><a href="public/images/03-confirm-the-fix-dark.png"><img src="public/images/03-confirm-the-fix-dark.png" alt="A claimed fix with Confirm and Reopen, dark theme" width="280"></a><br>Confirm the fix</td>
  </tr>
  <tr>
    <td align="center"><a href="public/images/04-history-dark.png"><img src="public/images/04-history-dark.png" alt="History of resolved and closed issues by month, dark theme" width="280"></a><br>History</td>
    <td align="center"><a href="public/images/05-report-a-fault-dark.png"><img src="public/images/05-report-a-fault-dark.png" alt="The report form with a list of places, dark theme" width="280"></a><br>Report</td>
    <td align="center"><a href="public/images/06-profile-dark.png"><img src="public/images/06-profile-dark.png" alt="The Profile page with bio, experience and seven link rows, dark theme" width="280"></a><br>Profile</td>
  </tr>
  <tr>
    <td align="center"><a href="public/images/07-people-dark.png"><img src="public/images/07-people-dark.png" alt="The People page with roles and approvals, dark theme" width="280"></a><br>People</td>
    <td align="center"><a href="public/images/08-places-change-log-dark.png"><img src="public/images/08-places-change-log-dark.png" alt="The Places page with a retire step open, dark theme" width="280"></a><br>Places</td>
    <td align="center"><a href="public/images/09-proof-dark.png"><img src="public/images/09-proof-dark.png" alt="The Integrity page with the last anchor status, dark theme" width="280"></a><br>Integrity</td>
  </tr>
  <tr>
    <td align="center"><a href="public/images/10-chat-dark.png"><img src="public/images/10-chat-dark.png" alt="A private chat between two members, dark theme" width="280"></a><br>Messages</td>
    <td align="center"><a href="public/images/11-meetings-dark.png"><img src="public/images/11-meetings-dark.png" alt="A new meeting with free and busy times, dark theme" width="280"></a><br>Meetings</td>
    <td align="center"><a href="public/images/12-identity-backup-dark.png"><img src="public/images/12-identity-backup-dark.png" alt="Identity backup, invite and connection status on the Profile page, dark theme" width="280"></a><br>Identity backup</td>
  </tr>
  <tr>
    <td align="center"><a href="public/images/13-member-profile-dark.png"><img src="public/images/13-member-profile-dark.png" alt="Another member's profile with bio and links, dark theme" width="280"></a><br>Member profile</td>
    <td align="center"><a href="public/images/14-home-dark.png"><img src="public/images/14-home-dark.png" alt="The Home page with what waits for you, dark theme" width="280"></a><br>Home</td>
    <td align="center"><a href="public/images/15-group-chat-dark.png"><img src="public/images/15-group-chat-dark.png" alt="A group chat with three members, dark theme" width="280"></a><br>Group chat</td>
  </tr>
  <tr>
    <td align="center"><a href="public/images/16-meeting-backup-dark.png"><img src="public/images/16-meeting-backup-dark.png" alt="Meeting backup settings with the last Storage backup, dark theme" width="280"></a><br>Meeting backup</td>
    <td align="center"><a href="public/images/17-showcase-dark.png"><img src="public/images/17-showcase-dark.png" alt="The Showcase page with a grid of project cards, dark theme" width="280"></a><br>Showcase</td>
    <td align="center"><a href="public/images/18-showcase-details-dark.png"><img src="public/images/18-showcase-details-dark.png" alt="One project with its links and About text, dark theme" width="280"></a><br>Project page</td>
  </tr>
</table>

</details>

<details>
<summary>Light theme</summary>

<table>
  <tr>
    <td align="center"><a href="public/images/01-board.png"><img src="public/images/01-board.png" alt="The Issue Tracker with four columns of reports" width="280"></a><br>Issue Tracker</td>
    <td align="center"><a href="public/images/02-why-not-closed-yet.png"><img src="public/images/02-why-not-closed-yet.png" alt="A new report with the three steps to closure" width="280"></a><br>Why not closed yet</td>
    <td align="center"><a href="public/images/03-confirm-the-fix.png"><img src="public/images/03-confirm-the-fix.png" alt="A claimed fix with Confirm and Reopen" width="280"></a><br>Confirm the fix</td>
  </tr>
  <tr>
    <td align="center"><a href="public/images/04-history.png"><img src="public/images/04-history.png" alt="History of resolved and closed issues by month" width="280"></a><br>History</td>
    <td align="center"><a href="public/images/05-report-a-fault.png"><img src="public/images/05-report-a-fault.png" alt="The report form with a list of places" width="280"></a><br>Report</td>
    <td align="center"><a href="public/images/06-profile.png"><img src="public/images/06-profile.png" alt="The Profile page with bio, experience and seven link rows" width="280"></a><br>Profile</td>
  </tr>
  <tr>
    <td align="center"><a href="public/images/07-people.png"><img src="public/images/07-people.png" alt="The People page with roles and approvals" width="280"></a><br>People</td>
    <td align="center"><a href="public/images/08-places-change-log.png"><img src="public/images/08-places-change-log.png" alt="The Places page with a retire step open" width="280"></a><br>Places</td>
    <td align="center"><a href="public/images/09-proof.png"><img src="public/images/09-proof.png" alt="The Integrity page with the last anchor status" width="280"></a><br>Integrity</td>
  </tr>
  <tr>
    <td align="center"><a href="public/images/10-chat.png"><img src="public/images/10-chat.png" alt="A private chat between two members" width="280"></a><br>Messages</td>
    <td align="center"><a href="public/images/11-meetings.png"><img src="public/images/11-meetings.png" alt="A new meeting with free and busy times" width="280"></a><br>Meetings</td>
    <td align="center"><a href="public/images/12-identity-backup.png"><img src="public/images/12-identity-backup.png" alt="Identity backup, invite and connection status on the Profile page" width="280"></a><br>Identity backup</td>
  </tr>
  <tr>
    <td align="center"><a href="public/images/13-member-profile.png"><img src="public/images/13-member-profile.png" alt="Another member's profile with bio and links" width="280"></a><br>Member profile</td>
    <td align="center"><a href="public/images/14-home.png"><img src="public/images/14-home.png" alt="The Home page with what waits for you" width="280"></a><br>Home</td>
    <td align="center"><a href="public/images/15-group-chat.png"><img src="public/images/15-group-chat.png" alt="A group chat with three members" width="280"></a><br>Group chat</td>
  </tr>
  <tr>
    <td align="center"><a href="public/images/16-meeting-backup.png"><img src="public/images/16-meeting-backup.png" alt="Meeting backup settings with the last Storage backup" width="280"></a><br>Meeting backup</td>
    <td align="center"><a href="public/images/17-showcase.png"><img src="public/images/17-showcase.png" alt="The Showcase page with a grid of project cards" width="280"></a><br>Showcase</td>
    <td align="center"><a href="public/images/18-showcase-details.png"><img src="public/images/18-showcase-details.png" alt="One project with its links and About text" width="280"></a><br>Project page</td>
  </tr>
</table>

</details>

Each screen has a dark version and a light version. The dark version is open and the light version is collapsed. Each screen is explained in [Screenshots](docs/screenshots.md).

## A fault's life

Picture a tap that drips in the shared washroom of a camp.

1. A resident reports it. It lands on the Issue Tracker as open.
2. A steward acknowledges it and posts the next step and an ETA.
3. The steward fixes the tap and claims the fix, with a note. A claim is not a closure.
4. The reporter confirms, or two other residents do. The claimant never can. The reporter can always reopen.
5. Each step is a signed event in its author's own log. Nothing is deleted.

<p align="center"><img src="public/images/anatomy-two-key-closure.svg" alt="Two-key closure: a steward claims the fix, then the reporter or two other residents confirm it." width="720"></p>
<p align="center"><em>A steward claims the fix. The reporter, or two other residents, turn the second key.</em></p>

The same life as a sequence, from the first report to a checkpoint:

```mermaid
sequenceDiagram
    participant R as Reporter
    participant S as Steward
    participant P as Every member's device
    participant L as LEZ
    R->>P: report, a signed event
    S->>P: acknowledge, update with next step and ETA
    S->>P: claim the fix, with a note
    Note over P: The board shows fix claimed, awaiting confirmation
    R->>P: confirm, or two other residents confirm
    Note over P: The board shows resolved
    P->>L: anchor, one checkpoint root, from the Integrity page
```

The full story and the state diagram are in [How it works](docs/how-it-works.md#a-faults-life).

## Who does what

| Role | What they do | Limit |
|---|---|---|
| Resident | Reports faults, confirms or reopens a fix, chats and meets | Can be named by the admin, or stay pseudonymous |
| Steward | Acknowledges, updates, claims a fix with a note, closes without a fix, marks duplicates | Always named. Never confirms their own claim |
| Admin | Does what a steward does. Approves people, grants roles with a reason everyone can see, manages places | Cannot grant or change admins |
| Super admin | Grants and changes admins. At most two per community | Nobody can revoke a super admin |

The full table is in [Features and roles](docs/features.md#who-does-what).

## Who sees what

| Data | Who can read it | Who can change it |
|---|---|---|
| Reports, updates, claims and confirms | Every member, and anyone who joins the community channel. Events are signed, not encrypted | Only the author, with a new signed event. Nobody can edit or delete one |
| Members and roles | Anyone. They sit in records on LEZ, and LEZ is public | An admin, with a write to LEZ. A super admin changes admins |
| Staff names, and resident names the admin gave | Every member | The admin grants a name with a reason. A resident can replace or clear a name |
| Private chat | The people in the chat. It is end to end encrypted by `chat_module` | The people in the chat |
| Meeting proposals and answers | The sender and the receiver. Pukaar seals each one for the receiver | The sender and the receiver |
| Meeting backup | You. It is encrypted on Logos Storage with a key from your Pukaar key | You |
| Checkpoint on LEZ | Anyone who can read the chain. It holds the community id, a root, an event count and the signer's Pukaar key. It never holds reports | Any active member, once for each community and root |
| Key file on disk | Your device. The file is not encrypted | You. The Profile page exports a password-protected backup |

What still leaks:

- Anyone who joins the community channel can read the community's events. The community id picks the channel, and the community id is public on LEZ.
- The roster is public on LEZ. It shows each member's LEZ account, Pukaar key and role.
- The community name and places sit in plain files in Storage.
- Your network address is not hidden.
- Pukaar does not hide who you are from someone who knows the community.
- Free or busy times go to every member while you share them.
- The chain shows that a community exists, how many members it has and how many events it had at each checkpoint.

The full tables and the full list are in [Security](docs/security.md#who-can-see-and-change-what) and [What still leaks](docs/security.md#what-still-leaks).

## Talk it through

The tap is still dripping, and the reporter wants to ask the steward a question. Pukaar has private chat (one to one and in groups) and meetings for up to eight people built in. The talk about a fault stays with the community, and nobody runs a server.

<p align="center"><img src="public/images/anatomy-logos-stack.svg" alt="The Logos modules under Pukaar: Delivery, Chat, Storage and LEZ." width="720"></p>
<p align="center"><em>Each part of Pukaar sits on a Logos module.</em></p>

Chat uses `chat_module` 0.3.0, meeting backup uses `storage_module` 3.0.2, and event sync uses `delivery_module` 0.4.0. Usage steps, the full table and the limits are in [Features and roles](docs/features.md#talk-it-through-in-the-same-app).

## How it fits together

Pukaar has two Logos modules and one on-chain program, `pukaar_communities`. The UI holds no rules. It asks the core for the board every 2 seconds and shows the answer. The core reads roles from LEZ and writes records to it.

```mermaid
flowchart LR
    subgraph local["Your device, inside Logos Basecamp"]
        ui["pukaar_ui<br/>QML pages"]
        core["pukaar_core<br/>Rust module"]
        logic["pukaar_logic<br/>all the rules"]
        disk[("Your copy<br/>of the logs")]
        ui -- "JSON calls" --> core
        core --> logic
        logic --- disk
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

| Path | What it does |
|---|---|
| `modules/pukaar_core/rust-lib/logic/` | `pukaar_logic`: events, chains, the reducer, sync, checkpoints, saving to disk and the identity backup. You test it with plain `cargo test` |
| `modules/pukaar_core/` | The Logos module. It moves bytes between the rules, the disk, Delivery, Storage, `chat_module` and the LEZ wallet |
| `modules/pukaar_ui/` | The QML pages: Home, Issue Tracker, Report, History, People, Messages, Meetings, Showcase, Places, Profile and Integrity |
| `programs/pukaar_communities/` | The program on LEZ. It holds the members, the roles, pointers to files and one checkpoint record for each community and root. The app calls it |
| `programs/pukaar_registry/` | The first program, with one anchor instruction. The app does not call it |
| `scripts/` | Demo windows, package builds, releases and the scripts that take screenshots |
| `docs/` | The long guides listed under [Go deeper](#go-deeper) |

The full diagram, the event format and the on-chain program are in [How it works](docs/how-it-works.md#architecture) and [On-chain component](docs/how-it-works.md#on-chain-component-pukaar_communities).

## Known limits

Pukaar is a pilot. These are the limits you meet first. The Roadmap uses the levels L1+, L2 and L3 for what comes next.

| Limit | What is planned |
|---|---|
| Pukaar records who said a fault was fixed. It cannot know whether the fault was fixed in the real world | Nothing. No app can know this |
| Pukaar does not hide who you are from someone who knows the community, or your network address | An anonymous reporting lane with a rate limit is in L3 of the [Roadmap](docs/roadmap.md) |
| The app anchors on the LEZ testnet by default, and a testnet can be reset. A scripted run of the testnet test, with an anchor, passed on 26 Oct 2026. There is no mainnet program yet | No plan yet. See [Deployments](docs/how-it-works.md#deployments) |
| The Integrity page does not compare the on-chain root with your device, so it never says an anchor is verified. See [Verifying an anchor yourself](docs/security.md#verifying-an-anchor-yourself) | No plan yet |
| Events are signed, not encrypted. Anyone who joins the community channel can read them | No plan yet |
| Roles live on LEZ, so a device needs chain reads. A revoke also changes how old events count | No plan yet |
| Packages are signed, but Basecamp does not enforce signatures yet | No plan yet. It depends on Basecamp |
| The key file on disk is not encrypted. The Profile page exports a password-protected backup | A password-sealed key file is in L2 of the [Roadmap](docs/roadmap.md) |
| There is no security audit yet | No plan yet |
| A community with no internet cannot sync | A LAN relay is in L2 of the [Roadmap](docs/roadmap.md) |
| Intel Macs and Windows are not supported | No plan yet |
| Pukaar runs on laptops only. It does not run on a phone | A phone path is coming soon. There is no date yet |

Each limit has a matching line in [Known limits and their roadmap items](docs/roadmap.md#known-limits-and-their-roadmap-items). The threat model is in [Security](docs/security.md#threat-model-and-claims).

## Build and test

Run the rules tests without Nix. You need a stable Rust toolchain:

```bash
cd modules/pukaar_core/rust-lib/logic
cargo test
cargo clippy --all-targets -- -D warnings
```

To run two Pukaar windows from source, one admin and one resident, you need Nix with flakes and Logos Basecamp 0.3.1. Then run:

```bash
scripts/demo.sh --clean
```

For the chain program you also need Docker, `logos-scaffold` and the RISC Zero toolchain. [Install and run](docs/install-and-run.md#prerequisites) lists every prerequisite.

| Command | What it covers |
|---|---|
| `cargo test` in `modules/pukaar_core/rust-lib/logic` | Events, chains, the reducer, sync, convergence, checkpoints, saving to disk and identity. CI runs it |
| `cargo clippy --all-targets -- -D warnings` | Lint checks. CI runs it |
| `cargo +nightly fuzz run decode` | The event decoder, with random input. Needs `cargo-fuzz`. CI runs a 60-second smoke run |
| `scripts/demo.sh --clean` | Two Pukaar windows, one admin and one resident, on one machine |
| `scripts/ui-shots.sh` | Offscreen screenshots of every state and page, light and dark. It fails on any QML warning |
| `scripts/build-lgx.sh all` | The `.lgx` packages. See `scripts/release.sh` for the signed release |
| `scripts/check-core-lgx.sh <core.lgx>` | Whether a core package loads on this host |

The other scripts, such as `scripts/window.sh`, `scripts/basecamp.sh` and `scripts/lez-local.sh`, are listed in [Developing](docs/developing.md#what-each-script-does). That page also covers the repository layout, the tech stack, contributing and how to cut a release.

## Go deeper

| Document | Open it to |
|---|---|
| [How it works](docs/how-it-works.md) | See how events, sync, checkpoints and the on-chain program fit together |
| [Features and roles](docs/features.md) | Know every feature, every role and the chat and meeting details |
| [Tutorial](docs/tutorial.md) | Learn Pukaar by doing: join or create a community, report a fault and close it |
| [Screenshots](docs/screenshots.md) | Read what each of the eighteen screens shows |
| [Install and run](docs/install-and-run.md) | Install Pukaar, run several profiles, upgrade or see the cost |
| [Security](docs/security.md) | Study the threat model, or confirm a signature or an anchor |
| [Developing](docs/developing.md) | Run the tests, build from source or cut a release |
| [Roadmap](docs/roadmap.md) | See what shipped and what comes next |

## License

Dual-licensed under [MIT](LICENSE-MIT) or [Apache-2.0](LICENSE-APACHE), at your option.

## Acknowledgements

Built on [Logos](https://logos.co) (Basecamp, Delivery, Storage, LEZ and `logos-scaffold`) for the Field Station civic reporting brief.
