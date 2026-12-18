# Tutorial

Learn Pukaar by doing: join or create a community, take the guided tour, report a fault and close it with two keys. [Back to the README](../README.md).

This tutorial is for a first-time resident, steward or admin. You will start a community, report a fault, work it as staff, close it, and keep your identity safe. Each part has a goal and numbered steps. After a key step, a line that starts with "Expected" says what you see.

## What you need

- Logos Basecamp 0.3.1.
- The Pukaar core package and the Pukaar UI package, installed in that order. See [Install and run](install-and-run.md).
- A second person, or a second Basecamp profile, for Parts 4 to 7. See [Install and run](install-and-run.md#if-something-goes-wrong) for how to run two profiles on one machine.

Some parts need a role. A role is the set of actions the community gives you. An admin grants it. The role table is in [Features and roles](features.md#who-does-what).

## The whole path of one fault

Parts 3 to 5 follow this path. Part 8 covers the last step.

```mermaid
sequenceDiagram
    participant R as Resident
    participant S as Steward
    participant Community as Every member's copy
    participant L as LEZ
    R->>Community: Report
    S->>Community: Acknowledge, Post update
    S->>Community: Claim fixed (with a note)
    R->>Community: Confirm it's fixed
    Note over Community: Resolved. Never deleted.
    R->>L: Anchor now, after Compute checkpoint
```

A steward cannot confirm their own claim. For the rules behind this, see [How it works](how-it-works.md#a-faults-life).

## Part 1: Start or join a community

Goal: be inside a community, or be waiting for approval to enter one.

To start a community as the admin:

1. Open Pukaar and find **Start a new community**.
2. Type a community name and your own name.
3. Edit the types of problem, or keep the ones given.
4. Add places with **Add a place**, or click **Start from the Dhun sample**.
5. Click **Create community**.
   Expected: the community goes to the chain. This can take a minute or two.
6. Open your profile and click **Copy** next to the community id. Send it to the people you invite.

To join a community as a resident:

1. Paste the community id under **Join**.
2. Click **Join**. This sends a request to the admin and costs no fee.
3. Open your Profile page. Read "Your code" aloud to the admin. This code is your fingerprint, a short code made from your key.
4. Wait for the admin to approve you.
   Expected: a waiting banner shows. Until approval you cannot report, meet or message.

Once you are in, the Pukaar pages open and the sidebar dots are green.

![Home page of Pukaar in dark mode](../public/images/14-home-dark.png)

If something goes wrong: the sidebar dots show Delivery, Chain and Storage. A dot that is not green means that part is offline or still connecting. See [Troubleshooting](#troubleshooting).

## Part 2: Take the guided tour

Goal: see the whole app in about one minute, with no risk.

The tour uses a sample community called Dhun Camp (sample). A **Sample community** pill shows while it runs. Nothing is real, nothing is sent, and nothing is written to your community.

1. After you are in a community, open Home.
2. Find the card "Take a one-minute tour". Do not click **Later**, because that hides the card for good.
3. Click **Take the tour**.
   Expected: the screen dims. One real part of the app shows through at a time.
4. Click through the steps: Home, the sidebar, Report, the Issue Tracker, a report's timeline, "A fix is not a closure", History, People, Messages, Meetings and your profile backup.
5. To leave early, press Esc or click **Skip tour**.

A member who waits for approval sees a shorter tour. It skips Report, History, Messages and Meetings.

To take the tour again, open your Profile, find the Guided tour section and click **Take the tour**.

Expected at the end: a step count such as "3 of 12" on each card, then you return to your own community.

## Part 3: Report a fault

Goal: put a fault on the record as a resident. You must be approved first.

1. Click **Report** in the sidebar.
2. Pick where it is from the places list, sorted by area. If the place is not listed, choose "Other" and describe it.
3. Pick what kind of problem it is.
4. Type the problem in the box "In a line or two". The limit is 500.
5. Click **Report**.
   Expected: the Issue Tracker opens, and your report sits in the Reported column. Use the switch for only your reports to find it.

If something goes wrong: the page says what is still missing next to the button, and the button stays off until you fill it in. A very long line in a script that uses many bytes per character can come back as "error: too long", because the limit counts bytes.

![The report form](../public/images/05-report-a-fault.png)

## Part 4: Work the fault

Goal: move the report forward as a steward, and claim a fix with a note.

1. Open the Issue Tracker and click the new report.
2. Find the group "For stewards".
3. Click **Acknowledge**.
   Expected: the reporter can see that someone has seen the report.
4. Type the next step in "Next step" and the hours in "ETA (hours)". Then click **Post update**.
   Expected: the update shows in the timeline with your name.
5. Fix the problem in the real world.
6. Type what was done in the "Note" box.
7. Click **Claim fixed (say what was done)**.
   Expected: the report moves right to In progress, and the card says who still has to act. A claim is not a closure.

A button stays off until its note is filled in. The page says why it is off.

![Why a report is not closed yet](../public/images/02-why-not-closed-yet.png)

## Part 5: Close it with two keys

Goal: close the report with the confirmation of the people who raised it.

Two keys means two kinds of approval. The reporter alone can confirm. Otherwise two residents who did not claim the fix must confirm.

1. As the reporter, open the report from the Issue Tracker.
2. Look at the fix in the real world.
3. If the fix held, click **Confirm it's fixed**.
4. If you are not the reporter, click **Confirm (N of 2 residents so far)**. You are one of two residents.
   Expected: after the confirmation, the report moves to the Resolved column. Open History to find it.
5. If the fix did not hold, open "Still broken? Reopen", type a reason and click **Reopen (reason)**.
   Expected: the report goes back to Reported with its whole history.

The person who claimed the fix can never confirm it. The reporter can always reopen. Any closed report can be reopened.

![Confirm the fix](../public/images/03-confirm-the-fix.png)

## Part 6: Admin tasks

Goal: approve people, grant roles, keep places up to date and send the changes.

1. Open **People**.
2. Under "Waiting for approval", ask the new person to read their code aloud.
3. If the code matches, click **Grant resident**. For a steward, type a name and click **Grant steward**.
4. Type a reason for the role and confirm. Everyone in the community can see the reason.
5. Open **Places** to add a place, or to edit, retire, remove or restore one. Each of these asks for a reason.
6. Click the button that reads "Send" and a count of changes, such as "Send 2 changes".
   Expected: the person moves into the member list with their role, and the waiting count drops. This can take a minute or two.

Granting only queues the change. You must send it for it to go to the chain.

If something goes wrong: a place with open issues cannot be retired, and only a place that nobody ever reported can be removed. A duplicate place code is refused.

Only a super admin can grant or change admins. A community has at most two super admins. See [Features and roles](features.md#who-does-what).

![People page](../public/images/07-people.png)

## Part 7: Talk it through

Goal: ask a question about a fault in private, and plan a meeting.

1. Open **Messages**.
2. Click **New chat** and pick a member. You can also click **Message** on a row in People.
3. For a group, click **New group**, give it a name and pick the members.
4. Write your message. A new chat holds the first message for about ten seconds while the other side joins.
   Expected: unread dots show on the Messages tab and on chat rows for the other side.
5. To meet, open **Meetings** and choose one to eight members.
6. Pick a length and a free time, then click **Send proposal**.
7. Each person accepts or declines on their own.
   Expected: the meeting is confirmed after everyone answers and at least one person accepts.

More detail is in [Talk it through](features.md#talk-it-through-in-the-same-app). Chat needs the Logos key service to start. See [What is not promised](features.md#what-is-not-promised).

![Private chat](../public/images/10-chat.png)

## Part 8: Keep yourself safe

Goal: be able to return as the same person, and trust the record.

1. Open your **Profile**.
2. Find the identity backup section.
3. Choose a password and click **Export identity**. Store the file and the password in a safe place.
   Expected: you have a saved backup file.
4. On a new install, use **Restore your identity** and the same password.
5. Open the Issue Tracker or History and click the **Integrity** link in the status strip.
   Expected: the page names the time of the last anchor and the events it covers.
6. Click **Compute checkpoint**.
   Expected: the page lists the event count and the start of the root.
7. Click **Anchor now** and confirm. This writes one record to the chain and costs about 0.0007 LEZ from your network account. This step works only when the `pukaar_communities` program is deployed on the chain that your app uses.
   Expected: the page says the anchor is on its way, which takes a minute or two.

If something goes wrong: if your network account balance is too low, the page says so before you anchor. If this record is already anchored, nothing is sent.

Nothing is ever deleted in Pukaar. A rejected action is kept and shown, and a removed place is only hidden. The Integrity page does not compare the on-chain root with your device. It never says an anchor is verified. Only a read of the record from LEZ confirms an anchor. See [Security](security.md#verifying-an-anchor-yourself) for the steps.

![Identity backup](../public/images/12-identity-backup.png)

## What next

- [Features and roles](features.md) lists every feature and role.
- [How it works](how-it-works.md) explains events, sync and checkpoints.
- [Install and run](install-and-run.md) covers profiles, upgrades and the cost.
- [Security](security.md) covers the threat model and how to check a package.
- [Screenshots](screenshots.md) shows every screen.

## Troubleshooting

- You are waiting for approval. Read your code aloud to the admin. You cannot report, meet or message until the admin approves you.
- The sidebar says **offline**. Open the Basecamp log and look for `Failed to send message`. Then check your internet link.
- Messages do not arrive after an upgrade. Quit Basecamp fully and start it again.
- Two members cannot see each other. Make sure that every device runs a Pukaar build on the same network, `logos.dev`.
- Two people on one machine share one identity. Give each person their own profile.
- You lost your device. Restore your identity from the password-sealed backup. A restored identity waits for its own history before it can act.
