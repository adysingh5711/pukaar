// Every word and image path on the home page lives here. Components map over it.
// Wording follows docs/idea-docs/Pukaar-Website-Communications-Program.md.

export const links = {
  repo: "https://github.com/adysingh5711/pukaar",
  issues: "https://github.com/adysingh5711/pukaar/issues",
  release: "https://github.com/adysingh5711/pukaar/releases/tag/v0.4.2",
  docs: "https://github.com/adysingh5711/pukaar/tree/main/docs",
  security: "https://github.com/adysingh5711/pukaar/blob/main/docs/security.md",
  basecamp: "https://github.com/logos-co/logos-basecamp",
  logos: "https://logos.co",
  wiki: "https://parallelwiki.org/wiki/projects/pukaar",
  repoSource: "https://pukaar-logos.vercel.app/basecamp",
  advisory: "https://github.com/adysingh5711/pukaar/security/advisories/new",
  signerEntry: "https://github.com/adysingh5711/pukaar/blob/main/public/install/logos-repo.json",
} as const;

// The maker is named in the repo's trusted-signer entry and is the GitHub owner of the repo.
export const maker = { name: "Aditya Singh", github: "https://github.com/adysingh5711", handle: "adysingh5711" } as const;

// Pages inside this site.
export const routes = {
  home: "/",
  install: "/install",
  about: "/about",
  contact: "/contact",
  privacy: "/privacy",
  terms: "/terms",
  security: "/security",
} as const;

export const site = {
  name: "Pukaar",
  version: "v0.4.2",
  title: "Pukaar: community app and tool for any shared place",
  liner: "Where the community speaks up and follows through.",
  description:
    "Pukaar is a community app and tool for any shared place, built on Logos Basecamp. Report faults, chat and meet. A fix counts only when residents confirm it.",
};

// Image slots with their real pixel sizes. Prompts: IMAGE-PROMPTS.md.
// Both the modern housing set (/mock/modern/) and camp set (/mock/camp/) are preserved.
export const images = {
  hero: { src: "/mock/modern/hero.jpg", w: 1376, h: 768, alt: "Dusk over a shared housing co-op walkway, one bollard light unlit" },
  streetlight: { src: "/mock/modern/scene-streetlight.jpg", w: 896, h: 1200, alt: "An unlit architectural lamppost with open wiring panel along a concrete walkway" },
  courtyard: { src: "/mock/modern/scene-courtyard.jpg", w: 1264, h: 848, alt: "A shared courtyard with a stainless water pillar dripping into a bucket" },
  confirm: { src: "/mock/modern/resident-confirm.jpg", w: 896, h: 1200, alt: "Two residents check a repaired water tap and confirm it on a laptop" },
  steward: { src: "/mock/modern/steward-at-work.jpg", w: 1264, h: 848, alt: "A steward replaces a washer on a shared tap" },
  meeting: { src: "/mock/modern/community-meeting.jpg", w: 1376, h: 768, alt: "Co-op residents meet under a pendant lamp in a concrete communal pavilion" },
  texture: { src: "/mock/modern/texture.jpg", w: 1024, h: 1024, alt: "" },
} as const;

export const campImages = {
  hero: { src: "/mock/camp/hero.jpg", w: 1376, h: 768, alt: "Dusk over a shared camp lane, one streetlight dark" },
  streetlight: { src: "/mock/camp/scene-streetlight.jpg", w: 896, h: 1200, alt: "A dead streetlight over a lane between houses" },
  courtyard: { src: "/mock/camp/scene-courtyard.jpg", w: 1264, h: 848, alt: "A shared courtyard with a water tap and washing lines" },
  confirm: { src: "/mock/camp/resident-confirm.jpg", w: 896, h: 1200, alt: "Two residents check a repaired tap and confirm it on a laptop" },
  steward: { src: "/mock/camp/steward-at-work.jpg", w: 1264, h: 848, alt: "A steward replaces a washer on a shared tap" },
  meeting: { src: "/mock/camp/community-meeting.jpg", w: 1376, h: 768, alt: "Residents meet under a tin roof in the evening" },
  texture: { src: "/mock/camp/texture.jpg", w: 1024, h: 1024, alt: "" },
  og: { src: "/mock/camp/og.png", w: 1200, h: 630, alt: "Pukaar" },
} as const;

export type ImageSlot = { src: string; w: number; h: number; alt: string };

// Header nav. Hash links point at home sections, so they work from any page.
export const nav = [
  { href: "/#closure", label: "How it closes" },
  { href: "/#app", label: "One app" },
  { href: "/#record", label: "The record" },
  { href: routes.install, label: "Install" },
];

export const hero = {
  meaning: "pukaar · पुकार · a call",
  title: site.liner,
  lede: "Pukaar is one app for a shared place: reports, chat, meetings and a showcase of what members built. A steward can claim a fix, but it shows as done only after the reporter, or two other residents, confirm it. Every action is signed and synced between members, and no company server holds the only copy.",
  pillars: ["Speak up", "Meet", "Show", "Follow through"],
  limits: "Pilot v0.4.2 · unaudited · the key file on your disk is not encrypted · Mac and Linux laptops only, phone path coming soon",
  // The call card: a fault's record as it stands, last line still waiting.
  call: {
    code: "W1",
    place: "Water tap by the community hall",
    text: "Tap at the community hall leaks all night.",
    log: [
      { who: "Meera", what: "reported it", when: "24 Oct 21:30" },
      { who: "Carlos Mendes", what: "acknowledged · next: replace washer", when: "25 Oct 08:10" },
      { who: "Carlos Mendes", what: "claimed the fix · washer replaced", when: "27 Oct 09:30" },
    ],
    waiting: "Waiting for Meera, or 2 other residents",
  },
};

export const problem = {
  title: "Whoever runs the log decides what resolved means.",
  lede: "Taking in a report is easy. Closing it is where fault reporting fails.",
  rows: [
    { label: "Spreadsheet", body: "One person holds the file. They mark a row done, and the row is done. Nobody else can tell what changed or when." },
    { label: "Group chat", body: "Chat is fine for talk. Faults and decisions get lost in it. A report scrolls away, and nobody can say which faults are still open." },
    { label: "Paper log", body: "It lives in one office. A page can be torn out, and a fixed fault and a forgotten one look the same." },
  ],
  source: "In FixMyStreet, a council decides whether the public can reopen a report. In Pukaar, the reporter always can.",
};

export const closure = {
  title: "Claimed is not closed.",
  lede: "A fix is a claim until a resident confirms it.",
  steps: [
    { title: "A resident reports it", body: "A category, one line and a place from the site's list. It lands on the Issue Tracker as open.", shot: "05-report-a-fault", alt: "The report form with a grouped list of places" },
    { title: "A steward picks it up", body: "The steward acknowledges it and posts the next step and an ETA. A card that misses its target turns red, so a stalled report shows to everyone.", shot: "01-board", alt: "The Issue Tracker with four columns of reports" },
    { title: "The steward claims the fix", body: "The claim must say what was done. The card moves to Fix claimed, awaiting confirmation, and stays in progress.", shot: "02-why-not-closed-yet", alt: "A report with the three steps to closure" },
    { title: "A resident confirms it", body: "The reporter confirms, or two other residents do. The steward who claimed the fix never can. If the tap still drips, the reporter reopens it with a reason.", shot: "03-confirm-the-fix", alt: "A claimed fix with Confirm and Reopen" },
    { title: "The story stays in the history", body: "Each step is a signed event in its author's own log. Resolved issues move to History after 14 days and can still be reopened.", shot: "04-history", alt: "History of resolved and closed issues by month" },
  ],
};

// The four pillars from the message house. Each tile links to its section.
export const pillars = {
  title: "One app for the whole site.",
  lede: "Reports sit next to the chat, the meetings and the people who look after the place.",
  tiles: [
    { title: "Speak up", body: "Report a fault. Everyone sees it move from reported to in progress to resolved. A card that misses its target turns red.", href: "#closure", more: "How it closes" },
    { title: "Work together", body: "Private chat, group chat, meetings with up to eight invitees and free or busy times, and a Showcase of what members built.", href: "#together", more: "Chat and meetings" },
    { title: "Run the site in the open", body: "A Home page that shows what waits for you. People, Places and roles. Admins approve each person and grant roles with a reason everyone can read.", href: "#roles", more: "Who is in charge" },
    { title: "Follow through", body: "A claim is not a closure. The reporter can always reopen. The steward who claimed can never confirm. Nothing is deleted.", href: "#record", more: "The record" },
  ],
};

export const together = {
  title: "Talk it through in the same app.",
  lede: "Members need no separate chat app or calendar tool. A resident can ask the steward a question, or the two of them can pick a time to look at the tap.",
  items: [
    { title: "Private chat", body: "Message any active member. Chat is end-to-end encrypted and needs the Logos key service to start.", shot: "10-chat", alt: "A private chat between two members" },
    { title: "Group chat", body: "A named chat with a member list. A member who joins later does not see the earlier messages.", shot: "15-group-chat", alt: "A group chat with its member list" },
    { title: "Meetings", body: "Invite one to eight members and see who is free or busy before you pick a time. Proposals and answers are signed and sealed for the receiver.", shot: "11-meetings", alt: "A new meeting with free and busy times" },
    { title: "Showcase", body: "Each approved member can add up to six projects. The Showcase is visible only to members of the site.", shot: "17-showcase", alt: "The Showcase grid of members' projects" },
  ],
  rule: [
    { k: "Inside the confirm rule", v: "Issues. A fix counts as done only after the reporter, or two other residents, confirm it." },
    { k: "Outside the confirm rule", v: "Chat, group chat, meetings and the Showcase. Free or busy times go to every member while you share them." },
  ],
};

export const roles = {
  title: "This constrains whoever is in charge.",
  lede: "Admins grant roles with a reason everyone in the site can read, and the log shows it. Every member sees who has which role.",
  list: [
    {
      name: "Resident",
      can: "Reports faults and follows them. Confirms a fix as the reporter, or as one of two residents who did not claim it. Reopens a fix that did not hold. Chats and meets other members.",
      cannot: "Cannot report, meet or message until an admin approves them. May be named by the admin, and can replace that name or stay pseudonymous.",
    },
    {
      name: "Steward",
      can: "Acknowledges reports, posts the next step and an ETA, claims a fix with a note, closes as won't-fix with a reason, and marks duplicates.",
      cannot: "Can never confirm their own claim. Always named.",
    },
    {
      name: "Admin",
      can: "Does what a steward does. Approves each person after hearing their fingerprint read aloud, grants and revokes roles with a reason, and manages places.",
      cannot: "Cannot grant or change admins. Cannot change a super admin.",
    },
    {
      name: "Super admin",
      can: "Grants and changes admins. Moves an admin to steward, or removes them, after a notice. Can add a second super admin or transfer the role.",
      cannot: "A site has at most two. Nobody can revoke a super admin or change their role.",
    },
  ],
  committee: "Nobody argues about whether it was fixed. A fix counts as done when the resident who reported it says so, and the committee gets the credit.",
};

export const record = {
  title: "Is anything ever deleted?",
  lede: "There is no delete event, action or button anywhere in Pukaar. An invalid event is kept, marked rejected, and shown.",
  // Illustration of signed events. Hashes are shortened examples.
  events: [
    { seq: 41, author: "meera", action: "report", note: "W1 tap leaks all night", hash: "3f9a…c210" },
    { seq: 17, author: "carlos", action: "acknowledge", note: "replace washer, ETA 2 d", hash: "a07e…19bd" },
    { seq: 18, author: "carlos", action: "claim_resolved", note: "washer replaced", hash: "d4c1…7e02" },
    { seq: 19, author: "carlos", action: "confirm", note: "rejected: claimant can't confirm", hash: "88b0…e5f4", rejected: true },
    { seq: 42, author: "meera", action: "confirm", note: "dry this morning", hash: "1c6d…40aa" },
  ],
  facts: [
    { k: "Signed and chained", v: "Every author's events are signed and link to the one before. A rewrite shows as a fork." },
    { k: "A full copy each", v: "Each member's app keeps a full copy of the site's record. Messages travel over Logos Delivery, the Logos peer-to-peer network. No company server holds the only copy." },
    { k: "Checkpoints on LEZ", v: "Checkpoints can be anchored on LEZ. Today this runs on a local test chain only. The app never says an anchor is verified." },
  ],
  shot: { name: "09-proof", alt: "The Integrity page with the last anchor status" },
  statusTitle: "What works today",
};

export const pilot = {
  title: "What ran at Dhun?",
  body: [
    "The Dhun residency ran with residents only. No staff took part.",
    "The step where a steward claims a fix was not tested with real staff.",
  ],
  note: "No figures are public yet. These slots fill in after the next run.",
  figures: ["Reports filed", "Share confirmed by the reporter", "Share reopened", "Median time to confirm"],
  pending: "To be added",
};

export const install = {
  title: "How do I get Pukaar?",
  lede: "You need Logos Basecamp 0.3.1, a Mac with Apple silicon or 64-bit Linux, and an internet link.",
  steps: [
    { title: "Add the source", body: "In Basecamp, open Package Manager and add the Pukaar source." },
    { title: "Install core, then UI", body: "Install the core package first, then the UI package. Quit Basecamp fully and start it again." },
    { title: "Join your site", body: "Paste the site id under Join a site, then read your fingerprint aloud so the admin can approve you." },
  ],
  phone: "Coming soon: a phone path. No date yet.",
};

export const faq: { q: string; a: string }[] = [
  { q: "What is Pukaar?", a: "Pukaar is a community app for any shared place, such as a pop-up city, a camp, a building or a neighborhood. It works as a community tool for reports, chat, meetings and a showcase of what members built. It is a Logos Basecamp app." },
  { q: "Is Pukaar a web3 community tool?", a: "Yes. It is built on the Logos web3 stack, and it works the same for any community. Members sign their own events, every member holds a full copy of the site record, and messages travel over Logos Delivery, the Logos peer-to-peer network. You do not need a wallet or coins to use it." },
  { q: "Can a pop-up city use Pukaar?", a: "Yes. A pop-up city, a residency, a camp, a co-op or a building uses the same app: reports, chat, meetings and a showcase for one site. Its members need Logos Basecamp on a Mac with Apple silicon or on 64-bit Linux. The Dhun residency ran Pukaar with residents only." },
  { q: "Is Pukaar the same as Pukaar Community or Pukaar.ai?", a: "No. This Pukaar is an open-source app on Logos Basecamp. It is not affiliated with other products named Pukaar, such as Pukaar Community, Pukaar.ai or Pukaar Eco." },
  { q: "How does a fix close?", a: "A steward claims the fix, with a note. The claim counts after the reporter, or two other residents, confirm it. The person who claims the fix can never confirm it, and the reporter can always reopen it." },
  { q: "Can a steward close their own fix?", a: "No. A steward can claim a fix and must say what was done. Only the reporter, or two residents who are not the claimant, can confirm it." },
  { q: "Does it blame the committee?", a: "It records who said what, and it protects the committee. When someone says it was fixed and another says it was not, the resident who reported it decides, and the committee gets the credit." },
  { q: "Can anyone delete a report?", a: "No. There is no delete event, action or button. A removed place is only hidden, and its signed events stay in everyone's log." },
  { q: "Which computers does Pukaar run on?", a: "Pukaar runs on a Mac with Apple silicon and on 64-bit Linux (Intel, AMD or ARM). Intel Macs and Windows are not supported. It needs Logos Basecamp 0.3.1 or higher." },
  { q: "Will it run on my phone?", a: "Not yet. A phone path is coming soon, with no date yet. Today Pukaar runs on a Mac with Apple silicon or on 64-bit Linux." },
  { q: "Is there a server to run?", a: "No company server holds the only copy. Every member holds a full copy of the site record, and messages travel over Logos Delivery, the Logos peer-to-peer network, which needs an internet link. Sites with no internet are not supported yet." },
  { q: "How do I join a site?", a: "Open Pukaar and paste the site id under Join a site. The admin gives you the site id. Then read your fingerprint aloud so the admin can approve you." },
  { q: "What does Pukaar cost?", a: "Using Pukaar is free, with no account with us. You do not need a wallet or coins to use it, and there is nothing to buy. A public LEZ anchor will cost a small fee in the LEZ token." },
  { q: "Are chat and meetings included?", a: "Yes. Private chat, one to one and in groups, and meetings for up to eight people are built in. Chat is end-to-end encrypted and needs the Logos key service to start. Meeting history is backed up in encrypted form on Logos Storage." },
  { q: "Where does my data live if my laptop dies?", a: "Export the identity backup from your Profile page, and it restores your identity on a new install. Every member holds a full copy of the site record. Your meeting history has an encrypted backup on Logos Storage." },
];

export const footer = {
  line: "Pukaar is an independent app built on Logos Basecamp. Dual-licensed MIT or Apache-2.0. Not affiliated with other products named Pukaar, such as Pukaar Community or Pukaar.ai.",
  links: [
    { href: links.repo, label: "GitHub" },
    { href: links.release, label: "Release v0.4.2" },
    { href: links.docs, label: "Docs" },
    { href: links.security, label: "Security" },
    { href: routes.install, label: "Install" },
  ],
};
