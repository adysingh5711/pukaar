.pragma library
// The guided tour: one step per dimmed screen. A step names the page it shows, an optional `setup` the view does
// first ("openIssue"), the lit items (by objectName) with a short callout each and the side the callout sits on,
// and `roles` (who sees the step; none = everyone, a pending user included). `pendingBody` replaces the body for
// a user with no role yet. A step whose targets are all off screen is skipped by the overlay. Callouts stay under ~9 words.

var APPROVED = ["Resident", "Steward", "Admin"]

var steps = [
    { page: "home", title: "Welcome to Pukaar",
      body: "This is a sample community, so you can look around safely. Nothing you see is real, and nothing is sent.",
      targets: [{ name: "stageBar", label: "Where every open issue stands", side: "above" },
                { name: "needsList", label: "What waits for you", side: "below" }] },
    { page: "home", title: "Find your way",
      body: "The sidebar lists every part of the community. The bell keeps your notices, and the dots show if the network is working.",
      pendingBody: "The sidebar lists the parts of the community. Report, Messages and Meetings unlock once an admin approves you.",
      targets: [{ name: "nav", label: "Every part of the community", side: "right" },
                { name: "nav-bell", label: "Your notices collect here", side: "right" },
                { name: "navDots", label: "Green dots mean all is well", side: "right" }] },
    { page: "report", roles: APPROVED, title: "Report a problem",
      body: "Pick what is wrong and where it is, then say it in a line. A steward sees it in the Issue Tracker.",
      targets: [{ name: "reportCategory", label: "Pick what is wrong", side: "above" },
                { name: "reportPlaces", label: "Pick where it is", side: "above" }] },
    { page: "board", title: "The Issue Tracker",
      body: "A report moves from left to right as people work on it. Open any card to see its story.",
      targets: [{ name: "boardColumns", label: "Reported, in progress, resolved, closed", side: "above" }] },
    { page: "board", setup: "openIssue", title: "A report's timeline",
      body: "Everything that happens to a report is written here, in order, and nothing is deleted.",
      targets: [{ name: "issueTimeline", label: "Everything that happened, in order", side: "left" }] },
    { page: "board", setup: "openIssue", title: "A fix is not a closure",
      body: "When a steward says a fix is done, that is only a claim. The reporter confirms it before the issue is closed.",
      targets: [{ name: "issueWhy", label: "Who must confirm, and why", side: "left" }] },
    { page: "history", roles: APPROVED, title: "History",
      body: "Resolved and closed issues stay here for good, and any of them can be reopened.",
      targets: [{ name: "historyFilters", label: "Search and filter the record", side: "below" },
                { name: "historyList", label: "Every closed issue, newest first", side: "above" }] },
    { page: "people", title: "People and fingerprints",
      body: "Each person has a fingerprint, a short code made from their key. A new person reads theirs aloud, and an admin approves them only if it matches.",
      targets: [{ name: "pendingList", label: "Admins approve new people here", side: "above" },
                { name: "memberList", label: "Everyone here, with their role", side: "above" }] },
    { page: "messages", roles: APPROVED, title: "Messages",
      body: "Write privately to one member or a small group. Only the people in the chat can read it.",
      targets: [{ name: "chatList", label: "Your chats", side: "right" }] },
    { page: "meet", roles: APPROVED, title: "Meetings",
      body: "Ask one or more members to meet. Times show in your own timezone.",
      targets: [{ name: "meetGrid", label: "Requests, upcoming and new meetings", side: "above" }] },
    { page: "profile", title: "Your profile and backup",
      body: "Your identity is a key that lives only on this device. Back it up with a password to come back as the same person after a reinstall.",
      targets: [{ name: "identityBackup", label: "Back up your identity here", side: "left" }] },
    { page: "home", title: "That is the tour",
      body: "You can take it again any time from your Profile. Closing this returns you to your own community.",
      pendingBody: "Report, Messages and Meetings unlock once an admin approves you. You can take the tour again from your Profile.",
      targets: [] }
]

// The steps one user sees; `role` is "" while pending.
function forRole(role) {
    return steps.filter(function (s) { return !s.roles || s.roles.indexOf(role) >= 0 })
                .map(function (s) { return Object.assign({}, s, { body: !role && s.pendingBody ? s.pendingBody : s.body }) })
}
