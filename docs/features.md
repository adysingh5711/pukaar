# Features and roles

The full feature list, the role table and the chat and meeting details, for readers who want to know what members get. [Back to the README](../README.md).

Pukaar is an issue tracker for a shared community such as a camp or a building. This page is for residents, stewards, admins and evaluators. You will learn what each role can do, what the app offers and how chat and meetings work. To try it step by step, use the [Tutorial](tutorial.md). To see each screen, use [Screenshots](screenshots.md).

## Which role am I

- You report faults and confirm fixes: you are a resident. Go to [Who does what](#who-does-what) and [Your first 10 minutes](#your-first-10-minutes).
- You work on reports and claim fixes: you are a steward.
- You approve people and manage places: you are an admin.
- You grant admins: you are a super admin. The community creator is the first one.
- You are judging the app: read [Why](#why), then [Features](#features). For the design, read [How it works](how-it-works.md). For the claims and limits, read [Security](security.md).

## Your first 10 minutes

As a resident:

1. Paste the community id under **Join** and read your fingerprint aloud to the admin.
2. Wait for the admin to approve you. Until then you cannot report, meet or message.
3. Open **Report**, pick where it is and what kind of problem it is, and describe the fault.
4. Follow your report on the Issue Tracker. When a steward claims a fix, choose **Confirm** or reopen it.

As a steward:

1. Open the Issue Tracker and pick a new report.
2. Acknowledge it and post the next step and an ETA.
3. Fix the problem in the real world, then claim the fix with a note. A claim is not a closure.

As an admin:

1. Click **Start a new community** and fill in the guided form.
2. Add places, or start from the Dhun sample.
3. Share the community id. Approve each person after you hear their fingerprint read aloud.
4. Grant roles with a reason. Press the **Send** button, which counts your queued changes, to put them on the chain.

## Why

Taking in a fault report is easy. Closing it is where fault reporting fails, because whoever runs the system decides what counts as "resolved". In FixMyStreet, the best-known open-source tool, whether the public can even reopen a closed report is a per-council setting.

Pukaar takes that power away from the operator. The community keeps the whole record, and the same rules apply to everyone.

| What you get | How it works |
|---|---|
| A report nobody can delete | Every member holds a full replica. There is no delete event, action or button anywhere. An invalid event is kept, marked `rejected`, and shown. |
| A fix that needs your word | A steward can claim a fix. Only the reporter, or two distinct residents who are not the claimant, can confirm it. The reporter can always reopen. |
| Names you can see | Stewards and admins are always named, by the admin's grant. Residents may be named by the admin when approved, and can replace that name or clear it to stay pseudonymous. Every staff update and fix claim must say what was done. |
| A history that stays put | Per-author hash chains expose any rewrite (a fork proof). Checkpoints anchored on LEZ fix the history even for people who join later. |
| One app for the community | The Issue Tracker, private chat with groups, meetings and a Home page that shows what waits for you all live in the same app. There is no server to run. |

## Who does what

| Role | What they do | Limits |
|---|---|---|
| Resident | Reports faults and follows them. Confirms a fix as the reporter, or as one of two residents who did not claim it. Reopens a fix that did not hold. Chats and meets other members. | May be named by the admin, and can replace that name or stay pseudonymous. A member who waits for approval cannot report, meet or message yet. |
| Steward | Acknowledges reports, posts updates with the next step and an ETA, claims a fix with a note, closes as won't-fix with a reason, and marks duplicates. | Always named. A claim is not a closure, and a steward can never confirm their own claim. |
| Admin | Does everything a steward does. Approves each person after hearing their fingerprint read aloud, grants and revokes roles with a reason everyone in the community can see, and manages the community's places. | Cannot grant or change admins. Cannot change a super admin. |
| Super admin | Grants and changes admins. Can add a second super admin, remove the other one, or transfer the role. | The community creator's key is the first super admin. A community has at most two. Nobody can revoke a super admin or change their role. |

Roles live on LEZ, in one Member record for each member. An admin changes a role with a write to LEZ. The full table of actions by role is in [Security](security.md#who-can-see-and-change-what).

## Limits at a glance

| Limit | Value |
|---|---|
| Super admins per community | 2 |
| People invited to one meeting | 1 to 8, besides you |
| Meeting description | 500 characters |
| Showcase projects per member | 6 |
| Links per Showcase project | 6 |
| Profile bio and experience | 400 characters each |
| Profile links | 7, each address at most 30 characters |
| Report text and notes | 500 |

The rest of the limits are in [What is not promised](#what-is-not-promised) and in [Security](security.md#threat-model-and-claims). Planned work is on the [Roadmap](roadmap.md).

## Features

| Area | What members get |
|---|---|
| Report and track | Home page, Issue Tracker with type and area filters, a report form with a searchable places list, sorted by area, the staff workflow and two-key closure |
| People and roles | Join with the community id, fingerprint approval, named staff, super admins, profiles |
| Talk | Private chat, one to one and in groups, with unread dots. Meetings for up to eight people with free or busy times, reminders and an encrypted backup. See [Talk it through](#talk-it-through-in-the-same-app) |
| Showcase | Up to six projects per member, with a cover, links and the GitHub description and README. See [Showcase](#showcase-what-members-built) |
| Notices | A notifications panel |
| Places | A table of places with status and open issues, with search and an area filter |
| Safety | Identity backup, the Integrity page, nothing ever deleted |

The full list is below.

<details>
<summary>All features</summary>

- Home: the first page after you open a community. It greets you, shows the community name, counts open and recently fixed issues, and lists what waits for you: unread chats, meeting requests, issues past their target (staff), your open reports, and people waiting for approval (admin).
- Issue Tracker (the page that was called Board): every open report in four columns, from reported to fixed, with a switch for only your reports. Filter by type and area.
- History: past reports, with filters for type and area.
- Report where and what: a place picked from the community's searchable list, sorted by area (or "Other" with a description), the kind of problem, and one line.
- Staff workflow: acknowledge, post updates with the next step and an ETA, claim a fix (a note is required), close as won't-fix, or mark a duplicate. Overdue and waiting-for-48 h cards are highlighted. Actions that cannot be undone ask for confirmation first, and a disabled button says why it is disabled.
- Two-key closure: only the reporter, or two residents who aren't the claimant, can confirm a fix. The reporter can always reopen.
- People: join with the community id. The admin approves each person after hearing their fingerprint read aloud. Staff are always named by the admin. The admin may name a resident too, and residents can change that name or stay pseudonymous. Every member sees who has which role (residents and stewards read-only) and a Removed list that says who removed each person, when and why. Admins can revoke a role, with a reason everyone in the community can see asked in a confirm step, and can use **Grant resident again** or **Grant steward again**. The removed person's app says who removed them and why, and their past reports and timeline entries are marked "former member".
- Super admins: the community creator's key is the first super admin. A community has at most two. A super admin can add a second super admin, remove the other one, or transfer the role. Nobody can revoke a super admin or change their role. Only super admins grant or change admins. Admin notices, which once moved an admin to another role on a set date, are not in v0.4.2.
- Private chat with groups: members message each other one to one or in groups, with a member list, unread dots on the Messages tab and on chat rows, and a Message action on People rows and member pages. A group recovers when a member restarts. A person who joins a group later does not see earlier messages.
- Meetings: propose a time to one member or up to eight. Each person answers on their own. A meeting is confirmed when everyone has answered and at least one accepts. Set a custom length, start time and reminder lead, see who is free or busy, add a description, and leave a meeting. Meeting data is backed up in encrypted form on Logos Storage, and the chain keeps a pointer so you can restore it.
- Showcase: each approved member adds up to six projects: a name, a tagline, a description, a GitHub repository and links (live demo, source code, slides, paper and files, every one an https link). Pukaar reads the repository's description, README and preview card once, and again on Refresh (at most every 10 minutes). Only members of the community see the projects. See [Showcase](#showcase-what-members-built).
- Notifications panel: app notices wait in one panel that closes when you click outside it. Info notices expire.
- Navigation: Home, Issue Tracker, Report, History, People, Messages, Meetings, Showcase and Places for every member. The admin also sees a count of people waiting on People. A member who waits for approval cannot report, meet or message yet, and sees one banner in place of those controls.
- Community setup: the admin creates a community from a guided form: community name, their own name, editable types of problem, and a places table that starts empty (or from the Dhun sample). Service rules (acknowledge and fix targets in hours, open reports per person) are plain fields with explanations.
- Places: every member sees the places in a table with their status and open issues, with search and an area filter. Each place has a code, a name and an optional area, such as Dining hall. Only the admin adds places and can **edit** a place's name or area (its code never changes). A place in use can be **retired** (blocked while it has open issues), and a retired place offers "Report as Other at this spot". A place nobody ever reported can be **removed**: it is hidden from every list, like a retired place. The admin can **restore** a retired or removed place. Retire, remove and restore each ask for a reason. A duplicate code is refused, and the core rejects place changes from anyone but the admin.
- Profile: the "you" block in the sidebar opens a page with your name, your identity backup, the community id to invite someone, your reports and "Leave this community". Each member also has a profile with a bio, experience (up to 400 characters each) and up to seven links, each address at most 30 characters. A privacy switch hides these from other members.
- Identity backup: on the Profile page, export a password-sealed copy of your identity (Argon2id + XChaCha20-Poly1305) and restore it on a new install. A restored identity waits for its own history before it can publish, so it can't fork its own chain.
- Integrity (formerly Proof): click **Compute checkpoint** to build a checkpoint of everyone's history, then click **Anchor now** to write it to LEZ with the `pukaar_communities` program. Any approved member can do this. It costs about 0.0007 LEZ from the member's network account. The chain features work only after the `pukaar_communities` program is deployed on LEZ v0.4.1, which is still to do. The Integrity page shows when the last anchor was recorded and what it covers, and warns when there is none, when it is older than 24 hours, or when this device cannot rebuild its root. The page does not compare the on-chain root with this device, so it never says an anchor is verified. See [Verifying an anchor yourself](security.md#verifying-an-anchor-yourself). For how checkpoints work, see [How it works](how-it-works.md#events-order-and-sync).
- Nothing is ever deleted: rejected actions are kept and shown. "Removed" places are only hidden. Their signed events stay in everyone's log. A forked chain is flagged, and every replica settles on the same branch.
- One identity, one device: your key is your identity, with one membership and one role for you in each community. Run it on one device at a time. A restored identity waits for its own history before it can act.

</details>

## Showcase: what members built

![Showcase page with a grid of project cards, a search field and the All, Live demo and Slides filter](../public/images/17-showcase.png)

The Showcase page is a grid of the projects of the community's members. Each card shows the cover, the project name, two lines of tagline (or the GitHub description) and an icon for each kind of link. Search by name, tagline or member, or show only the projects with a live demo or with slides. A project with no cover shows its initials on a coloured tile.

![A project's page with its links, the About text, who built it and the cover](../public/images/18-showcase-details.png)

A card opens the project's page: its links in a fixed order (live demo, source code, slides, paper, files), the About text (the description, or else the README from GitHub), the member who built it and the cover. A link opens only after you confirm it, like the links on a member's page. On your own project you can edit it, refresh it from GitHub and remove it.

| Part | How it works |
|---|---|
| Who can add | Any approved member, up to six projects. A person who waits for approval sees the page with a plain explanation, and the form is off. Admins cannot hide projects in this version |
| GitHub | From `github.com/owner/repo`, your app reads the repository description, the README (as plain text, at most 4000 bytes) and GitHub's preview card, from fixed GitHub addresses only. It never opens your demo, slides or paper links. If GitHub cannot be read, the project is saved anyway with the reason |
| Cover | An image file on your device that you pick with Choose image or type the path of (the form shows it, or says why it is refused, at once), else GitHub's preview card of the repository (PNG, JPEG or WebP, at most 200 KiB). A refresh from GitHub never replaces your own image, and Use GitHub card instead goes back to the card |
| Who sees it | Your projects travel as one signed file, sealed with the community key, in Logos Storage. Only members of the community can open it. Every change publishes a new version that replaces the older one |
| How it travels | The file and each cover are in Logos Storage. A signed announce on Delivery tells the members, and a member who was offline asks for what it missed. Each app checks the SHA-256 and the signature, and accepts the file only from an active member whose key matches the chain |

## Talk it through, in the same app

The tap is still dripping, and the reporter wants to ask the steward a question. Pukaar has private chat and meetings built in, so the talk about a fault stays with the community. Members need no separate chat app or calendar tool, and nobody runs a server.

### How a member uses it

1. Open **Messages** and choose **New chat**, then pick a member. You can also choose **Message** on that person's row in People or on their member page.
2. For a group, choose **New group**, give it a name and pick the members. Each member joins within a minute or two.
3. Write your message. A new chat holds the first message for about ten seconds while the other side joins. A message that cannot go yet shows as waiting and goes out later.
4. To meet, open **Meetings** and choose one to eight members. Pick a length and a free time, add a short description if you like, and send the proposal. **1:1 meeting** on a People row does the same for one person.
5. Each invitee accepts or declines on their own. The meeting is confirmed once everyone has answered and at least one person accepts. A reminder shows before the start, while the app is open.

### What members get

| Feature | What it does |
|---|---|
| One to one chat | Message any active member. The Messages tab lists chats that have messages, with a preview and a time |
| Groups | A named chat with a member list. A group recovers when a member restarts |
| Unread dots | Shown on the Messages tab and on chat rows. Home lists the chats that wait for you |
| Meetings | One organizer and one to eight invitees. Custom length, start time and description (up to 500 characters) |
| Free or busy | You see who is free or busy before you choose a time. Only times are shared, never titles. You can share with the community or with nobody |
| Clash warning | The app names an overlap with another meeting. You can still send the proposal anyway |
| Reminders | Off, or a lead time you set, shown while the app is open |
| Backup | Your meeting history is encrypted, stored on Logos Storage, and findable from the chain on a new device |

### Why it matters

The talk about a fault sits next to the fault. A resident can ask the steward a question, or the two of them can pick a time to look at the tap, without leaving the app. There is no server to run. If you lose a device, you can restore your meeting history from the encrypted backup.

### Built on Logos

| Part | Logos module | What it does |
|---|---|---|
| Moving messages | `delivery_module` 0.4.0 | Carries chat messages, meeting proposals and answers between members. It also carries the community's event sync |
| Private chat | `chat_module` 0.3.0 | Wraps libchat to give end-to-end encrypted chat, one to one and in groups. Pukaar adds a signed address announcement so members can find each other |
| Meeting messages | `delivery_module` plus Pukaar's own seal | Pukaar signs each proposal and answer and seals it for the receiver. Delivery then carries it, so the community channel does not show who meets whom |
| Meeting backup | `storage_module` 3.0.2 | Holds one encrypted copy of your meeting history, locked with a key from your Pukaar key |
| Roles, history and backup pointer | LEZ (`pukaar_communities`) | Holds the members and their roles, and anchors history checkpoints. It also keeps one pointer per community and member to the newest backup. Meeting details never go on the chain |

### What is not promised

- A member who joins a group later does not see the earlier messages. Planned changes are on the [Roadmap](roadmap.md).
- A group join can take several minutes. A message sent to an old chat address is not sent again.
- Chat needs the Logos key service (`devnet.chat-kc.logos.co`) to start.
- Delivery gives no acknowledgement. A reminder shows only while the app is open.
- Free or busy times go to every member while you share them.
- We have not tested the chat screens live. We have not tested `storage_module` 3.0.2 with Pukaar.
