// Every word and image path on the site lives here. Components map over it.

export const links = {
  repo: "https://github.com/adysingh5711/pukaar",
  release: "https://github.com/adysingh5711/pukaar/releases/tag/v0.4.2",
  installPage: "https://pukaar-logos.vercel.app/",
  docs: "https://github.com/adysingh5711/pukaar/tree/main/docs",
  security: "https://github.com/adysingh5711/pukaar/blob/main/docs/security.md",
  basecamp: "https://github.com/logos-co/logos-basecamp",
  logos: "https://logos.co",
  repoSource:
    "https://raw.githubusercontent.com/adysingh5711/pukaar/main/public/install/logos-repo.json",
} as const;

export const site = {
  name: "Pukaar",
  version: "v0.4.2",
  title: "Pukaar: residents confirm the fix",
  description:
    "A community issue tracker for a camp, a building or a neighborhood. A steward claims a fix. The reporter, or two other residents, confirm it. Nothing is deleted, and no server holds the only copy.",
};

// Image slots. Placeholders are SVG; to use a real photo, drop it in
// public/mock/ and change the extension here. Prompts: IMAGE-PROMPTS.md.
// Both the modern housing set (/mock/modern/) and camp set (/mock/camp/) are preserved.
export const images = {
  hero: { src: "/mock/modern/hero.jpg", w: 2400, h: 1350, alt: "Dusk over a shared housing co-op walkway, one bollard light unlit" },
  streetlight: { src: "/mock/modern/scene-streetlight.jpg", w: 1600, h: 2000, alt: "An unlit architectural lamppost with open wiring panel along a concrete walkway" },
  courtyard: { src: "/mock/modern/scene-courtyard.jpg", w: 2400, h: 1600, alt: "A shared courtyard with a stainless water pillar dripping into a bucket" },
  confirm: { src: "/mock/modern/resident-confirm.jpg", w: 1600, h: 2000, alt: "Two residents check a repaired water tap and confirm it on a laptop" },
  steward: { src: "/mock/modern/steward-at-work.jpg", w: 2400, h: 1600, alt: "A steward replaces a washer on a shared tap" },
  meeting: { src: "/mock/modern/community-meeting.jpg", w: 2400, h: 1028, alt: "Co-op residents meet under a pendant lamp in a concrete communal pavilion" },
  texture: { src: "/mock/modern/texture.jpg", w: 1200, h: 1200, alt: "" },
  og: { src: "/mock/modern/og.png", w: 1200, h: 630, alt: "Pukaar" },
} as const;

export const campImages = {
  hero: { src: "/mock/camp/hero.jpg", w: 2400, h: 1350, alt: "Dusk over a shared camp lane, one streetlight dark" },
  streetlight: { src: "/mock/camp/scene-streetlight.jpg", w: 1600, h: 2000, alt: "A dead streetlight over a lane between houses" },
  courtyard: { src: "/mock/camp/scene-courtyard.jpg", w: 2400, h: 1600, alt: "A shared courtyard with a water tap and washing lines" },
  confirm: { src: "/mock/camp/resident-confirm.jpg", w: 1600, h: 2000, alt: "Two residents check a repaired tap and confirm it on a laptop" },
  steward: { src: "/mock/camp/steward-at-work.jpg", w: 2400, h: 1600, alt: "A steward replaces a washer on a shared tap" },
  meeting: { src: "/mock/camp/community-meeting.jpg", w: 2400, h: 1028, alt: "Residents meet under a tin roof in the evening" },
  texture: { src: "/mock/camp/texture.jpg", w: 1200, h: 1200, alt: "" },
  og: { src: "/mock/camp/og.png", w: 1200, h: 630, alt: "Pukaar" },
} as const;

export type ImageSlot = (typeof images)[keyof typeof images];

export const nav = [
  { href: "#closure", label: "How it closes" },
  { href: "#record", label: "The record" },
  { href: "#screens", label: "Screens" },
  { href: "#install", label: "Install" },
];

export const hero = {
  meaning: "pukaar · पुकार · a call",
  title: ["A report stays open", "until a resident", "says it's fixed."],
  lede: "Pukaar is an issue tracker for a shared site: a camp, a building, a neighborhood. A steward can say the streetlight is fixed. Only the person who reported it, or two other residents, can make that true.",
  // The call card: a fault's record as it stands, last line still waiting.
  call: {
    code: "W1",
    place: "Hand pump by the temple",
    text: "Tap at the temple pump leaks all night.",
    log: [
      { who: "Meera", what: "reported it", when: "24 Oct 21:30" },
      { who: "Suresh Kumar", what: "acknowledged · next: replace washer", when: "25 Oct 08:10" },
      { who: "Suresh Kumar", what: "claimed the fix · washer replaced", when: "27 Oct 09:30" },
    ],
    waiting: "Waiting for Meera, or 2 other residents",
  },
};

// Sample reports from the Dhun Camp sample site, for the marquee.
export const reports = [
  { code: "W1", text: "Hand pump gives no water", state: "Reported" },
  { code: "P1", text: "Drain blocked in lane 4", state: "In progress" },
  { code: "W2", text: "Tank lid missing by the school", state: "Resolved" },
  { code: "B1", text: "Bin overflowing at the market gate", state: "Reported" },
  { code: "P2", text: "Light out behind the clinic", state: "Closed: won't fix" },
  { code: "W1", text: "Tap at the temple pump leaks", state: "Fix claimed" },
];

export const problem = {
  title: "Whoever runs the log decides what resolved means.",
  lede: "Taking in a report is easy. Closing it is where fault reporting fails.",
  rows: [
    { label: "Spreadsheet", body: "One person holds the file. They mark a row done, and the row is done. Nobody else can tell what changed or when." },
    { label: "Group chat", body: "The report scrolls away under a hundred other messages. Nobody can say which faults are still open." },
    { label: "Paper log", body: "It lives in one office. A page can be torn out, and a fixed fault and a forgotten one look the same." },
  ],
  source: "In FixMyStreet, the best-known open-source tool, whether the public can even reopen a closed report is a per-council setting.",
};

export const closure = {
  title: "Claimed is not closed.",
  lede: "Picture a tap that drips in the shared washroom of Dhun Camp.",
  steps: [
    { title: "A resident reports it", body: "A category, one line and a place from the site's list. It lands on the Issue Tracker as open.", shot: "05-report-a-fault", alt: "The report form with a grouped list of places" },
    { title: "A steward picks it up", body: "The steward acknowledges it and posts the next step and an ETA. A card that misses its target turns red, so a stalled report shows to everyone.", shot: "01-board", alt: "The Issue Tracker with four columns of reports" },
    { title: "The steward claims the fix", body: "The claim must say what was done. The card moves to Fix claimed, awaiting confirmation, and stays in progress.", shot: "02-why-not-closed-yet", alt: "A report with the three steps to closure" },
    { title: "The reporter turns the second key", body: "The reporter confirms, or two other residents do. The steward who claimed the fix never can. If the tap still drips, the reporter reopens it with a reason.", shot: "03-confirm-the-fix", alt: "A claimed fix with Confirm and Reopen" },
    { title: "The story stays in the history", body: "Each step is a signed event in its author's own log. Resolved issues move to History after 14 days and can still be reopened.", shot: "04-history", alt: "History of resolved and closed issues by month" },
  ],
};

export const record = {
  title: "Nothing is deleted.",
  lede: "There is no delete event, action or button anywhere in Pukaar. An invalid event is kept, marked rejected, and shown.",
  // Illustration of signed events. Hashes are shortened examples.
  events: [
    { seq: 41, author: "meera", action: "report", note: "W1 tap leaks all night", hash: "3f9a…c210" },
    { seq: 17, author: "suresh", action: "acknowledge", note: "replace washer, ETA 2 d", hash: "a07e…19bd" },
    { seq: 18, author: "suresh", action: "claim_resolved", note: "washer replaced", hash: "d4c1…7e02" },
    { seq: 19, author: "suresh", action: "confirm", note: "rejected: claimant can't confirm", hash: "88b0…e5f4", rejected: true },
    { seq: 42, author: "meera", action: "confirm", note: "dry this morning", hash: "1c6d…40aa" },
  ],
  facts: [
    { k: "Hash chains", v: "Every author's events link to the one before. A rewrite shows up as a fork, and every replica keeps the same branch." },
    { k: "Anchors on LEZ", v: "A checkpoint of everyone's history is anchored on the Logos Execution Zone, so the record holds even for people who join later." },
    { k: "Honest status", v: "The Integrity page shows when the last anchor was recorded and warns when it is older than 24 hours. The app never claims an anchor is verified." },
  ],
  shot: { name: "09-proof", alt: "The Integrity page with the last anchor status" },
};

export const p2p = {
  title: "No server holds the only copy.",
  lede: "Every member holds a full copy of the site. The copies sync peer to peer over Logos Delivery, and every device computes the same Issue Tracker from them.",
  facts: [
    "Every 60 seconds each device sends the newest event of each author. Three peers answer.",
    "Late joiners, restarts and sites on a local network catch up with no store node.",
    "Private chat and meetings for up to eight people ride on the same modules.",
  ],
  modules: [
    { part: "Event sync and messages", module: "delivery_module 0.4.0" },
    { part: "Private chat", module: "chat_module 0.3.0" },
    { part: "Meeting backup", module: "storage_module 3.0.2" },
    { part: "History checkpoints", module: "LEZ · pukaar_registry" },
  ],
};

export const screens = [
  { name: "14-home", label: "Home", alt: "The Home page with what waits for you" },
  { name: "01-board", label: "Issue Tracker", alt: "The Issue Tracker with four columns of reports" },
  { name: "03-confirm-the-fix", label: "Confirm the fix", alt: "A claimed fix with Confirm and Reopen" },
  { name: "09-proof", label: "Integrity", alt: "The Integrity page with the last anchor status" },
  { name: "07-people", label: "People", alt: "The People page with roles and approvals" },
  { name: "10-chat", label: "Messages", alt: "A private chat between two members" },
  { name: "11-meetings", label: "Meetings", alt: "A new meeting with free and busy times" },
  { name: "17-showcase", label: "Showcase", alt: "The Showcase grid of members' projects" },
];

export const roles = [
  {
    name: "Resident",
    does: "Reports faults and follows them. Confirms a fix as the reporter, or as one of two residents who did not claim it. Reopens a fix that did not hold.",
    limit: "May be named by the admin, or stay pseudonymous.",
  },
  {
    name: "Steward",
    does: "Acknowledges reports, posts the next step and an ETA, claims a fix with a note, closes as won't-fix with a reason, marks duplicates.",
    limit: "Always named. Never confirms their own claim.",
  },
  {
    name: "Admin",
    does: "Does what a steward does. Approves each person after hearing their fingerprint read aloud, grants roles with a reason everyone can see, manages places.",
    limit: "Cannot grant or change admins. Super admins do that, at most two per site.",
  },
];

export const install = {
  title: "Get Pukaar",
  lede: "Version 0.4.2 ships as two .lgx packages for Logos Basecamp 0.3.1. It runs on a Mac with Apple silicon or on 64-bit Linux. Intel Macs and Windows are not supported.",
  steps: [
    { title: "Add the source", body: "In Basecamp, open Package Manager and add this source." },
    { title: "Install core, then UI", body: "Install pukaar-core first, then pukaar-ui. Quit Basecamp fully and start it again." },
    { title: "Join your site", body: "Paste the site id under Join a site, then read your fingerprint aloud so the admin can approve you." },
  ],
  cost: "Nothing to run today. Each member needs a laptop with Basecamp and an internet link.",
};

export const faq = [
  { q: "Can a steward close their own fix?", a: "No. A steward can claim a fix and must say what was done. Only the reporter, or two residents who are not the claimant, can confirm it." },
  { q: "Can anyone delete a report?", a: "No. There is no delete event, action or button. A removed place is only hidden, and its signed events stay in everyone's log." },
  { q: "Is there a server to run?", a: "No. Every member holds a full copy and the copies sync peer to peer over Logos Delivery." },
  { q: "Do residents have to use their real names?", a: "Stewards and admins are always named. A resident may be named by the admin, and can replace that name or clear it to stay pseudonymous." },
  { q: "What if I lose my laptop?", a: "Export a password-sealed identity backup from your Profile page and restore it on a new install. Your meeting history has its own encrypted backup on Logos Storage." },
  { q: "Does Pukaar verify the LEZ anchor for me?", a: "No. The app does not read LEZ itself, so it never says an anchor is verified. The security notes show how to check one yourself." },
];

export const footer = {
  line: "Built on Logos Basecamp for the Field Station civic reporting brief. Dual-licensed MIT or Apache-2.0.",
  links: [
    { href: links.repo, label: "GitHub" },
    { href: links.release, label: "Release v0.4.2" },
    { href: links.docs, label: "Docs" },
    { href: links.security, label: "Security" },
  ],
};
