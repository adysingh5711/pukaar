// Offscreen screenshot driver for modules/pukaar_ui/Main.qml (run by ui-shots.sh).
// `logos` below stands in for the host bridge: Main.qml's unqualified `logos` resolves to it
// through the Loader's context, and it answers with fixture JSON shaped like pukaar_core's
// (logic/src/node.rs identity_json, community_info_json, issues_json, timeline_json, checkpoint_json).
// Args after "--": <Main.qml> <out dir> [scale: the PNGs are scale x the window size, re-rendered, default 1].
import QtQuick

Window {
    id: win
    width: 1280; height: 900; visible: true
    readonly property var args: Qt.application.arguments.slice(Qt.application.arguments.indexOf("--") + 1)
    readonly property var widths: [800, 1280, 1400]
    readonly property real shotScale: Number(args[2] || 1)
    readonly property int waitMs: Number(args[3] || 450)   // ms before each shot (SHOT_WAIT): raise it to tell a slow layout from a wrong one
    readonly property string only: args[4] || ""            // SHOT_ONLY: a regex on the PNG's name, to shoot just those
    function fileName(j) { return j.state + "-" + j.page + (j.anchor ? "-anchor-" + j.anchor : "") + (j.former ? "-former" : "") + (j.rows ? "-rows" : "") + (j.tag ? "-" + j.tag : "") + "-" + j.width + ".png" }
    // "admin" is a regular admin (Daniel is the super admin); "superadmin" is Asha as the only one.
    readonly property var states: ["none", "pending", "resident", "steward", "admin", "superadmin"]
    readonly property var pages: ["home", "board", "history", "report", "people", "places", "proof", "profile", "issue", "issue-new"]
    // The last-anchor states other than the default recent one: Integrity's block, Board's banner, History's strip.
    readonly property var anchorStates: ["never", "stale", "mismatch"]
    // Revoked roles: a removed device ("removed", as Yuki Tanaka), and the admin's view once r2 was removed ("former").
    // Places as the admin with retired places shown and the retire step open on a row (its objectName, the panel).
    readonly property var confirmJobs: [["placeRow-W2", "retire_location"]]
    // The last item: rows whose panel opens before the shot (People's revoke step on Meera's row).
    // Super admins: two of them; Daniel on notice, as Asha sees it and on Daniel's own Board; Daniel demoted
    // after the deadline (sealed by Carlos, one late action rejected); Asha's change and transfer steps open.
    readonly property var superJobs: [["superadmin2", "people"], ["superadmin2", "profile"], ["notice", "people"], ["noticed", "board"],
                                      ["noticed", "people"], ["demoted", "people"],
                                      ["superadmin", "people", [["memberRow-adadad", "change"], ["memberRow-a1a1a1", "transfer"]], "panels"]]
    // Another member's page (viewer, member): full profile with links, a steward (name and role only), a removed member, and our own.
    readonly property var memberJobs: [["resident", "admin"], ["resident", "steward"], ["admin", "gone"], ["resident", "resident"], ["resident", "r2"]]
    // Messages as the admin: a chat with Meera, and the Water team group (the key of its row).
    readonly property var chatJobs: [["dm", "7e".repeat(32)], ["group", "c0".repeat(32)]]
    readonly property var revokeJobs: [["removed", "board"], ["removed", "profile"], ["admin", "board", true], ["admin", "issue", true],
                                       ["admin", "people", true, [["memberRow-7e7e7e", "revoke"]]]]

    QtObject {
        id: logos
        property string state: "none"
        property string anchor: "recent"     // community_info last_anchor: recent, never, stale or mismatch
        property bool former: false          // r2 was removed: their reports and timeline entries say so
        property int count: 0                // showcase_list gives this many projects (the fixture's, repeated); 0 = as they are
        // Fixed within each half hour, so two runs in the same half hour give the same pixels.
        readonly property int now: Math.floor(Date.now() / 1800000) * 1800
        readonly property string community: "5173".repeat(16)
        readonly property var keys: ({ admin: "a1".repeat(32), admin2: "ad".repeat(32), steward: "5e".repeat(32), resident: "7e".repeat(32), r2: "72".repeat(32), pending: "9e".repeat(32), gone: "6a".repeat(32) })
        readonly property var names: ({ admin: "Asha Verma", admin2: "Daniel Okafor", steward: "Carlos Mendes", resident: "Meera Iyer", r2: null, pending: null, gone: "Yuki Tanaka" })
        readonly property var roles: ({ admin: "Admin", admin2: state === "demoted" ? "Steward" : "Admin", steward: "Steward", resident: "Resident", r2: "Resident" })
        function h(n) { return now - n * 3600 }
        // Who is looking (most states are a role's own key), and who the super admins are.
        readonly property string viewer: ({ removed: "gone", noticed: "admin2", superadmin: "admin", superadmin2: "admin", notice: "admin", demoted: "admin" })[state] || state
        readonly property var supers: state === "admin" ? ["admin2"] : state === "superadmin2" ? ["admin", "admin2"] : ["admin"]
        // Asha's notice to Daniel: running (a week to go), or ended and sealed by Carlos (`demoted`).
        function notice(sealed) {
            return { subject: keys.admin2, subject_name: names.admin2, by: keys.admin, by_name: names.admin, ts: h(20), outcome: "steward",
                     deadline: sealed ? h(10) : now + 7 * 86400, reason: "Missed two audits, and shared a key with a helper.", sealed: sealed,
                     sealed_by: sealed ? keys.steward : null, sealed_by_name: sealed ? names.steward : null, sealed_ts: sealed ? h(9) : null }
        }
        readonly property var notices: state === "notice" || state === "noticed" ? [notice(false)] : state === "demoted" ? [notice(true)] : []
        function member(who) {
            return { key: keys[who], fingerprint: keys[who].substr(0, 6), name: names[who], super_admin: supers.indexOf(who) >= 0,
                     demotions: state === "demoted" && who === "admin2" ? [notice(true)] : [] }
        }
        function revocation(age, reason) { return { by: keys.admin, by_name: names.admin, ts: h(age), reason: reason } }
        readonly property var revocations: ({ gone: revocation(30, "Left the camp."), r2: revocation(5, "Shared the community id outside the camp.") })
        function revoked() {
            return (former ? ["r2", "gone"] : ["gone"]).map(function (w) { return Object.assign(member(w), revocations[w]) })
        }
        function marked(i) { return Object.assign({}, i, { former: former && i.reporter === keys.r2 }) }
        function loc(code, label, area, extra) {
            return Object.assign({ code: code, label: label, area: area, state: "active", retired: false, retired_reason: "",
                removal_reason: "", removes_at: 0, renamed_from: null, ever_used: true, open_issues: 0 }, extra || {})
        }
        readonly property var locations: [
            loc("W1", "Water tap by the community hall", "Community hall", { open_issues: 2 }),
            loc("W2", "Tank by the school", "School lane", { renamed_from: "Old school tank" }),
            loc("B1", "Bin at the market gate", "Market", { open_issues: 1 }),
            loc("P1", "Drain on Street 4", "Street 4", { open_issues: 1 }),
            loc("P2", "Path behind the clinic", "Street 4", { state: "retired", retired: true, retired_reason: "Path closed for construction" }),
            loc("L1", "Streetlight pole 17", "", { ever_used: false })
        ]
        // community_info place_log: every kind, newest first, one over the 20 shown before "+N older".
        function pc(kind, code, age, reason, extra) {
            var l = locations.filter(function (x) { return x.code === code })[0]
            return Object.assign({ ts: h(age), by: keys.admin, by_name: names.admin, code: code,
                                   label: l ? l.label : "Old toilet block", kind: kind, reason: reason }, extra || {})
        }
        readonly property var placeLog: [
            pc("retired", "P2", 150, "Path closed for construction"),
            pc("removed", "T9", 280, "Demolished", { since: h(1000) }),
            pc("removal_started", "L1", 432, "Duplicate of P1: the same pole was entered twice when the camp map was first set up, so this copy goes.",
               { ends_at: now + 12 * 86400 }),
            pc("renamed", "W2", 500, "", { from: "Old school tank", to: "Tank by the school" }),
            pc("removal_undone", "L1", 650, "The pole is staying after all."),
            pc("removal_started", "L1", 700, "Not needed", { ends_at: h(700) + 720 * 3600 }),
            pc("restored", "P2", 900, "Path reopened"),
            pc("retired", "P2", 950, "Waterlogged"),
            pc("removal_started", "T9", 1000, "Demolished", { ends_at: h(280) }),
            pc("renamed", "P1", 1020, "", { from: "Drain, Street 4", to: "Drain on Street 4" }),
            pc("edited", "P1", 1050, ""),
            pc("edited", "B1", 1100, ""),
            pc("restored", "W1", 1150, "Tap repaired"),
            pc("retired", "W1", 1200, "Tap dry"),
        ].concat(["W1", "W2", "B1", "P1", "P2", "L1", "T9"].map(function (c, n) { return pc("added", c, 1400 + n, "") }))
        function progress(by, ts, note, next, eta) {
            return { by: keys[by], by_name: names[by], ts: h(ts), note: note, next_step: next, eta_h: eta, due_ts: eta ? h(ts) + eta * 3600 : 0 }
        }
        function issue(n, status, stage, code, cat, text, rep, o) {
            var l = locations.filter(function (x) { return x.code === code })[0]
            return Object.assign({ id: String(n).repeat(64).substr(0, 64), status: status, stage: stage, category: cat, location: code,
                location_label: l ? l.label : null, location_renamed_from: l ? l.renamed_from : null, location_retired: !!(l && l.retired),
                landmark: "", text: text, progress: null, reporter: keys[rep], reporter_name: names[rep], claimant: null, confirms: 0,
                reopen_count: 0, reported_ts: h(o.age), acked_ts: null, claimed_ts: null, ack_overdue: false, fix_overdue: false, awaiting_48h: false }, o)
        }
        readonly property var issues: [
            issue(1, "Open", "Reported", "W1", "Water", "The water tap gives no water. It has been dry for two days.", "resident", { age: 30, ack_overdue: true }),
            issue(2, "Acknowledged", "Reported", "B1", "Garbage", "Bin overflowing onto the road since Monday.", "r2",
                  { age: 60, acked_ts: h(50), fix_overdue: true, progress: progress("steward", 50, "Seen, truck booked.", "", 24) }),
            issue(3, "InProgress", "In progress", "P1", "Drainage", "The drain is blocked. When it rains, water runs into the houses.", "resident",
                  { age: 20, acked_ts: h(18), progress: progress("steward", 6, "Crew cleared half the drain.", "Finish the rest tomorrow", 48) }),
            issue(4, "AwaitingConfirmation", "Fix claimed, awaiting confirmation", "W1", "Water", "Tap at the community hall leaks all night.", "resident",
                  { age: 120, acked_ts: h(110), claimed_ts: h(60), claimant: keys.steward, awaiting_48h: true, reopen_count: 1,
                    progress: progress("steward", 60, "Washer replaced.", "", 0) }),
            issue(5, "ConfirmedResolved", "Resolved", "W2", "Water", "Tank lid missing.", "r2",
                  { age: 100, acked_ts: h(98), claimed_ts: h(70), confirms: 1, progress: progress("steward", 48, "Confirmed by reporter.", "", 0) }),
            issue(6, "ClosedWontfix", "Closed: won't fix", "P2", "Streetlight", "Light out behind the clinic.", "resident",
                  { age: 200, acked_ts: h(190), progress: progress("admin", 100, "Path is closed for construction.", "", 0) }),
            issue(7, "Duplicate", "Closed: duplicate", "other", "Garbage", "Bin at the market gate is full.", "r2",
                  { age: 58, landmark: "Opposite the market gate", progress: progress("steward", 55, "Same as the B1 report.", "", 0) }),
            issue(8, "ConfirmedResolved", "Resolved", "B1", "Garbage", "Old bin broken.", "resident",
                  { age: 1300, acked_ts: h(1260), claimed_ts: h(1100), confirms: 1, reopen_count: 1, progress: progress("steward", 1080, "New bin installed.", "", 0) })
        ]
        function ev(n, kind, who, age, body, o) {
            return Object.assign({ id: String(n).repeat(64).substr(0, 64), kind: kind, author: keys[who], author_name: names[who], ts: h(age),
                body: body, rejected: null, anchored_tx: null, anchored_by: null, anchored_by_name: null, former: former && who === "r2" }, o || {})
        }
        function timeline(id) {
            var i = issues.filter(function (x) { return x.id === id })[0]
            if (!i) return null
            var rep = Object.keys(keys).filter(function (w) { return keys[w] === i.reporter })[0]
            var events = [ev("e0", "report", rep, i.reported_ts ? (now - i.reported_ts) / 3600 : 0, i.text)]
            if (i.status === "AwaitingConfirmation") events = events.concat([
                ev("e1", "acknowledge", "steward", 110, "Seen. Plumber on Thursday."),
                ev("e2", "claim_resolved", "steward", 90, "Fixed the tap."),
                ev("e3", "reopen", "resident", 85, "It is still dripping."),
                ev("e4", "confirm", "r2", 80, "", { rejected: "only the reporter can confirm before 48 h" }),
                ev("e5", "update", "steward", 70, "Ordered a new washer.", { anchored_tx: "ab12".repeat(16), anchored_by: keys.admin, anchored_by_name: names.admin }),
                ev("e6", "claim_resolved", "steward", 60, "Washer replaced."),
                ev("e7", "comment", "r2", 30, "Looks fine from outside.")])
            return { issue: marked(i), events: events }
        }
        function me() {
            if (state === "none") return { community: null, delivery: "Open" }
            var who = viewer
            return { key: keys[who], fingerprint: keys[who].substr(0, 6), role: roles[who] || null, name: names[who], community: community,
                     super_admin: supers.indexOf(who) >= 0, notice: state === "noticed" ? notice(false) : null,
                     revoked: revocations[who] || null, syncing_own_history: false, delivery: "Open",
                     bio: who === "admin" ? bio : "", experience: who === "admin" ? experience : "",
                     socials: who === "admin" ? links : [], private: who === "r2" }
        }
        readonly property string bio: "I live near the water tank and help with the taps."
        readonly property string experience: "Ten years as a plumber. I keep the camp's spare washers and tank lids."
        readonly property var links: [["github", "github.com/asha"], ["linkedin", "linkedin.com/in/asha"], ["telegram", "t.me/asha_verma"],
                                      ["website", "ashaverma.dev"], ["working", "github.com/asha/tap-log"]]
        // member_profile of one key, as node.rs member_profile_json shapes it.
        function memberPage(who) {
            var gone = who === "gone", role = gone ? null : roles[who], full = !gone && role !== "Steward"
            var hidden = who === "r2" && who !== viewer   // r2 keeps the profile private
            full = full && !hidden
            return { key: keys[who], fingerprint: keys[who].substr(0, 6), own: who === viewer, name: names[who], role: role, super_admin: supers.indexOf(who) >= 0,
                     private: who === "r2", 
                     name_signed_by_admin: role === "Steward", removed: gone, granted_at_ms: (now - 40 * 86400) * 1000, state: hidden ? "private" : "ready",
                     pointer: who === "admin" ? "announced" : "on_chain", announced_version: who === "admin" ? 3 : null,
                     bio: full ? bio : "", experience: full ? experience : "",
                     socials: full && who === "admin" ? links : [] }
        }
        function communityInfo() {
            return { community: community, name: "Riverside Camp", categories: ["Water", "Garbage", "Drainage", "Streetlight", "other"],
                locations: locations,
                removed_locations: [{ code: "T9", label: "Old toilet block", area: "Market", by: keys.admin, by_name: names.admin,
                                      reason: "Demolished", since: h(1000), removed_at: h(280) }],
                place_log: placeLog,
                members: ["admin", "admin2", "steward", "resident"].concat(former ? [] : ["r2"]).map(function (w) { var m = member(w); m.role = roles[w]; return m }),
                pending: [member("pending")], revoked: revoked(), super_admins: supers.map(member), notices: notices,
                rejected: state === "demoted" ? [{ id: "e9".repeat(32), kind: "role_grant", author: keys.admin2, author_name: names.admin2,
                                                   ts: h(8), reason: "only admin grants roles" }] : [], sla_ack_h: 24, sla_fix_h: 72, events: 42, forks: 0, forked_authors: [],
                chain: { block: 48213, ok: true, error: null, missing: false, read_ms: (now - 90) * 1000 }, storage: { pending: 0, error: null, ready: true },
                last_anchor: anchor === "never" ? null : { ts: h(anchor === "stale" ? 50 : 3), tx: "pda:Public/9f2c", by: keys.steward,
                    by_name: names.steward, events_covered: 33, reproducible: anchor !== "mismatch" } }
        }
        // meet_list: a request for us, an upcoming confirmed meeting, and two in the history.
        function meet(id, status, who, mine, ageH, len, desc, extra) {
            var s = (now + ageH * 3600) * 1000, you = { with: keys.admin, name: names.admin, you: true }
            var other = { with: keys[who], name: names[who], you: false }
            return Object.assign({ id: id, status: status, you: mine ? "requester" : "invitee", my_answer: mine ? "accepted" : "pending",
                organizer: mine ? you : other, invitees: [mine ? Object.assign({ state: "accepted" }, other) : Object.assign({ state: "pending" }, you)],
                start_ms: s, end_ms: s + len * 60000, desc: desc, clashes: { mine: [], theirs: [] }, log: [] }, extra || {})
        }
        function meetList() {
            return { share: true, lead_min: 10, meetings: [
                meet("m1", "proposed", "admin2", false, 24, 30, "Site walk: Street 4 drain"),
                meet("m2", "confirmed", "steward", true, 48, 30, "Tap check at W1"),
                meet("m3", "confirmed", "resident", true, -30, 15, "", { my_answer: "accepted" }),
                meet("m4", "cancelled", "steward", true, -60, 30, "Cancelled: tank visit", { cancelled_by_you: true })],
                backup: { cid: "zDvZRwzmAkX7cUbqZ4qL2pSn9Tjw", at_ms: h(2) * 1000, pointer: { state: "included" } } }
        }
        // chat_threads, chat_messages and chat_group_info, as Asha sees them (lib.rs shapes).
        function msg(mins, mine, text, who) {
            return { from_self: mine, content: text, ts_ms: (now - mins * 60) * 1000, old: false, queued: false,
                     sender_key: who ? keys[who] : null, sender_name: who ? names[who] : null }
        }
        readonly property string group: "c0".repeat(32)
        readonly property var chats: ({
            [keys.resident]: [msg(140, false, "Hi Asha, the tap at the community hall is dripping again."),
                              msg(139, false, "It started after the rain last night."),
                              msg(120, true, "Thanks, Meera. Carlos replaced the washer last week, so I will ask him to look again."),
                              msg(119, true, "Can you check if the drain next to it is clear?"),
                              msg(25, false, "The drain is clear. I will look at the tap again tonight.")],
            [group]: [msg(300, false, "The new washer is in at W1.", "steward"),
                      msg(290, false, "Good. Can we test the tank by the school tomorrow?", "admin2"),
                      msg(280, true, "Yes, 10:00 works for me."),
                      msg(12, false, "I will bring the spare tank lid.", "steward")],
            [keys.steward]: [msg(1500, true, "The bin at the market gate is full again."),
                             msg(1490, false, "Truck booked for tomorrow morning.")]
        })
        function thread(key, name, extra) {
            var m = chats[key], last = m[m.length - 1]
            return Object.assign({ key: key, name: name, preview: (last.sender_name ? last.sender_name.split(" ")[0] + ": " : "") + last.content,
                                   last_ms: last.ts_ms, queued: 0, history_only: false, has_address: true, unread: false }, extra || {})
        }
        function chatThreads() {
            return { unread: true, known: [keys.resident, keys.steward, keys.admin2], chat: { ok: true, status: { delivery: "online" } },
                     threads: [thread(group, "Water team", { group: true, members: 3, pending: 0, unread: true }),
                               thread(keys.resident, names.resident), thread(keys.steward, names.steward)] }
        }
        // showcase_list as ops.rs showcase_json shapes it: covers from a file (the Pukaar logo), monograms, and one with
        // more links than a card shows.
        function showcaseList() {
            var p = function (id, name, tag, who, links, extra) {
                return Object.assign({ id: id.repeat(32), name: name, tagline: tag, description: "", repo: "", links: links, about: "", readme: "",
                    image: null, image_url: null, image_cid: null, fetched_ms: 0, fetch_error: null, author: keys[who], author_name: names[who],
                    account: "acct", own: who === viewer }, extra || {})
            }
            var gh = function (r) { return ["code", "https://github.com/" + r] }
            return { community: "Riverside Camp", mine: 2, max: 6, can_add: state !== "pending", saving: false, error: null,
                     why: state === "pending" ? "Only approved members can add projects. An admin has not approved you yet." : null,
                     projects: state === "pending" ? [] : [
                p("a", "Pukaar", "A community accountability fixer where residents confirm the fix.", "admin", [["live", "https://pukaar.app"], gh("adysingh5711/pukaar")],
                  { repo: "adysingh5711/pukaar", image_url: Qt.resolvedUrl("../public/brand/pukaar-logo-color.png"), image_cid: "zb1", fetched_ms: (now - 3600) * 1000,
                    description: "Residents report what is broken and where. A steward picks it up, and the fix counts only when the person who reported it confirms it.\n\nEvery report is signed and kept on every device, so nothing goes missing." }),
                p("b", "Tap log", "", "admin", [gh("asha/tap-log")], { repo: "asha/tap-log", about: "A log of every tap repair in the camp, with the parts used.",
                  fetched_ms: (now - 7200) * 1000, fetch_error: "README: 404 Not Found" }),
                p("c", "Persona-Guard", "", "steward", [["live", "https://persona-guard.app"], gh("carlos/persona-guard"), ["paper", "https://arxiv.org/abs/2604.26360"]]),
                p("d", "Bosphorus", "Lending market on the Logos Execution Zone: isolated markets, private owners, zero-knowledge proofs on your own GPU.", "resident",
                  [gh("meera/bosphorus"), ["files", "https://drive.example.org/bosphorus"]]),
                p("e", "Desci Collaboration", "Data collection for open research, part of unblock research.", "admin2",
                  [gh("daniel/desci"), ["code", "https://github.com/daniel/desci-ui"], ["files", "https://f.example.org/1"], ["files", "https://f.example.org/2"], ["slides", "https://s.example.org"], ["paper", "https://p.example.org"]]),
                p("f", "Awaaz", "Anonymous voice speak-up rooms on Logos Messaging. No accounts, no servers.", "resident", [["slides", "https://slides.example.org/awaaz"]])] }
        }
        function sized(l, n) {
            l.projects = Array.from({ length: n }, function (_, i) { return Object.assign({}, l.projects[i % l.projects.length], { id: (i + "z").repeat(16) }) })
            return l
        }
        function reply(method, a) {
            switch (method) {
            case "showcase_list": return count ? sized(showcaseList(), count) : showcaseList()
            case "chain_status": return { key: "ok", writes: [], waiting: 0, refresh_waiting: 0, balance_lepta: 2500000000, floor_lepta: 1046608, low_lepta: 2093216 }
            case "chat_threads": return chatThreads()
            case "chat_messages": return { messages: chats[a[0]] || [] }
            case "chat_mark_read": return { ok: true }
            case "chat_group_info": return { ok: true, name: "Water team", history_only: false, mover: null, fallback: false, next: null,
                members: [{ key: keys.admin, name: names.admin, me: true, pending: false }, { key: keys.steward, name: names.steward, me: false, pending: false },
                          { key: keys.admin2, name: names.admin2, me: false, pending: false }] }
            case "meet_list": return meetList()
            case "meet_slots": return { shared: true, slots: [], theirs: a[0] === keys.steward ? [{ start_ms: h(3) * 1000, end_ms: h(2) * 1000 }] : [] }   // Carlos: busy earlier today
            case "meet_check": return { mine: [], theirs: [] }
            case "my_identity": return me()
            case "community_info": return communityInfo()
            case "list_issues": return issues.map(marked)
            case "issue_timeline": return timeline(a[0])
            case "member_profile": return memberPage(Object.keys(keys).filter(function (w) { return keys[w] === a[0] })[0])
            case "checkpoint_now": return { heads: [[keys.admin, 12]], heads_root: "c0ffee".repeat(10) + "abcd", n_events: 42, signer: keys.admin,
                sig: "5a".repeat(64), spel: "spel anchor --site-id " + community + " --heads-root … --payer <YOUR_PUBLIC_ACCOUNT>" }
            }
            return "error: the screenshot stub does not do " + method
        }
        function callModule(module, method, a) { return JSON.stringify(reply(method, a)) }
    }

    Loader { id: view; anchors.fill: parent }
    Item { id: focusSink }   // takes focus before each shot: a blinking text cursor would differ between runs

    property var jobs: {
        var out = []
        states.forEach(function (s) {
            widths.forEach(function (w) {
                if (s === "none") ["welcome", "create", "restore"].forEach(function (f) { out.push({ state: s, width: w, page: "first-run", firstRun: f, tag: f }) })
                else pages.forEach(function (p) { out.push({ state: s, width: w, page: p }) })
            })
        })
        superJobs.forEach(function (r) {
            [800, 1400].forEach(function (w) { out.push({ state: r[0], width: w, page: r[1], panels: r[2], tag: r[3] }) })
        })
        memberJobs.forEach(function (r) {
            [800, 1400].forEach(function (w) { out.push({ state: r[0], width: w, page: "member", who: r[1], tag: r[1] }) })
        })
        chatJobs.forEach(function (r) {
            [800, 1400].forEach(function (w) { out.push({ state: "admin", width: w, page: "messages", chat: r[1], tag: r[0] }) })
        })
        // Profile scrolled to the identity backup, the invite and the rest below the links.
        ;[800, 1400].forEach(function (w) { out.push({ state: "admin", width: w, page: "profile", scroll: "identityBackup", tag: "backup" }) })
        revokeJobs.forEach(function (r) {
            [800, 1400].forEach(function (w) { out.push({ state: r[0], width: w, page: r[1], former: !!r[2], panels: r[3] }) })
        })
        anchorStates.forEach(function (a) {
            [800, 1400].forEach(function (w) { ["proof", "board", "history"].forEach(function (p) { out.push({ state: "resident", width: w, page: p, anchor: a }) }) })
        })
        ;[800, 1400].forEach(function (w) { out.push({ state: "admin", width: w, page: "places", rows: true, panels: confirmJobs }) })
        // Places' add form and a row's edit step; the setup form's places table, from the sample (a click on its button).
        ;[800, 1400].forEach(function (w) {
            out.push({ state: "admin", width: w, page: "places", adding: true, tag: "add" })
            out.push({ state: "admin", width: w, page: "places", panels: [["placeRow-W2", "edit"]], tag: "edit" })
            out.push({ state: "none", width: w, page: "first-run", firstRun: "create", click: "Start from the Dhun sample", tag: "create-places" })
        })
        // Showcase: the collection, a project's details, the form of our own project, and a joiner who waits.
        ;[800, 1400].forEach(function (w) {
            out.push({ state: "admin", width: w, page: "showcase" })
            out.push({ state: "admin", width: w, page: "showcase", project: "a".repeat(32), tag: "details" })
            out.push({ state: "admin", width: w, page: "showcase", edit: "a".repeat(32), tag: "form" })
            out.push({ state: "pending", width: w, page: "showcase" })
        })
        // The grid with 1, 2, 3 and 7 projects, narrow to wide: three cards a row at most, a lone card a third wide.
        ;[800, 1100, 1400].forEach(function (w) { [1, 2, 3, 7].forEach(function (n) { out.push({ state: "admin", width: w, page: "showcase", count: n, tag: n + "-projects" }) }) })
        // Meetings: no new meeting (backup settings open), then with two people chosen, from the narrowest to a wide window.
        ;[800, 900, 1100, 1400, 1800].forEach(function (w) {
            out.push({ state: "admin", width: w, page: "meet", tag: "meetings" })
            out.push({ state: "admin", width: w, page: "meet", tag: "meetings-new", guests: ["steward", "resident"] })
        })
        // A pinned "i" (its tip wraps inside the window), and the first launch in a community: the tour starts by itself.
        ;[800, 1400].forEach(function (w) {
            out.push({ state: "none", width: w, page: "first-run", firstRun: "create", tip: "places", tag: "create-tip" })
            out.push({ state: "resident", width: w, page: "home", tour: true, tag: "tour" })
        })
        return only ? out.filter(function (j) { return new RegExp(only).test(fileName(j)) }) : out
    }
    property int job: -1
    function find(item, name) {
        if (item.objectName === name) return item
        for (var i = 0; i < item.children.length; i++) { var f = find(item.children[i], name); if (f) return f }
        return null
    }
    function findText(item, text) {
        if (item.text === text && item.clicked) return item
        for (var i = 0; i < item.children.length; i++) { var f = findText(item.children[i], text); if (f) return f }
        return null
    }
    function next() {
        if (++job >= jobs.length) { Qt.quit(); return }
        var j = jobs[job], v = view.item
        var anchor = j.anchor || "recent"
        if (!v || j.tour || logos.state !== j.state || logos.anchor !== anchor || logos.former !== !!j.former) {
            logos.state = j.state
            logos.anchor = anchor
            logos.former = !!j.former
            view.source = ""
            view.source = "file://" + args[0]
            v = view.item
            v.now = logos.now   // its clock too: a notice's deadline shows to the minute
            v.autoTour = !!j.tour   // off before its 800 ms timer fires: the other shots show the real pages
        }
        width = j.width
        v.closeIssue()
        v.firstRunView = j.firstRun || "welcome"
        var pane = ["issue", "issue-new"].indexOf(j.page)   // the pane on a claimed fix (a removed member's report with `former`), and on a new report (More)
        if (pane >= 0) { v.openPage("board"); v.openIssue(logos.issues[pane ? 0 : j.former ? 1 : 3].id) }
        else if (j.who) v.showMember(logos.keys[j.who])
        else if (j.chat) { v.applyChat(logos.reply("chat_threads")); v.openChat(j.chat) }
        else if (j.page !== "first-run") v.openPage(j.page)
        v.meetGuests = (j.guests || []).map(function (w) { return logos.member(w) })
        logos.count = j.count || 0
        if (j.page === "showcase") v.showcase = logos.reply("showcase_list")
        v.showId = j.project || ""
        v.showEdit = j.edit ? v.showcase.projects.filter(function (p) { return p.id === j.edit })[0] : null
        if (j.page === "proof") v.checkpoint = logos.reply("checkpoint_now")
        var rows = find(v, "placesPage")
        if (rows) find(rows, "showRetired").checked = !!j.rows
        if (rows) rows.adding = !!j.adding   // the add form above the list
        var members = find(v, "memberList")
        if (members) members.open = j.page === "people"   // an admin's opens collapsed: show its rows
        var backup = find(v, "meetBackup")
        if (backup) backup.open = j.tag === "meetings"   // the Storage backup, on the shot with no new meeting
        if (j.tip) find(v, "info-" + j.tip).pinned = true
        focusSink.forceActiveFocus()
        shot.start()
    }
    Timer {
        id: shot; interval: win.waitMs   // past the page swap (120 ms out, 160 ms in)
        onTriggered: {
            var j = win.jobs[win.job]
            j.waits = (j.waits || 0) + 1
            if (j.tour && j.waits < 4) return shot.restart()   // past the tour's 800 ms start
            if (j.panels && !j.armed) {   // the rows exist now: open their panels, then wait for the layout
                j.armed = true
                j.panels.forEach(function (c) { win.find(view.item, c[0]).panel = c[1] })
                return shot.restart()
            }
            if (j.click && !j.clicked) {   // a button of the page, by its text
                j.clicked = true
                win.findText(view.item, j.click).clicked()
                return shot.restart()
            }
            if (j.rows) {   // scrolled to the end of the page: the last row's confirm step
                var page = win.find(view.item, "placesPage").contentItem
                page.contentY = page.contentHeight - page.height
            }
            if (j.scroll) {   // scroll the page so the j.scroll item's header is at the top
                var to = win.find(view.item, j.scroll), f = to.parent
                while (f.contentY === undefined) f = f.parent
                f.contentY = Math.min(to.mapToItem(f.contentItem, 0, 0).y - 16, f.contentHeight - f.height)
            }
            focusSink.forceActiveFocus()   // again: an opened panel puts the cursor in its field
            ;(j.tip ? win.contentItem : view).grabToImage(function (r) {   // a tip is a popup, on the window's overlay
                r.saveToFile(win.args[1] + "/" + win.fileName(j))
                win.next()
            }, Qt.size(view.width * win.shotScale, view.height * win.shotScale))
        }
    }
    Component.onCompleted: {
        // Main.qml's Settings (the sidebar toggle) go to a store of their own, never toggled here: the
        // default width rule applies, whatever the qml runtime remembered from another session.
        Qt.application.organization = Qt.application.name = "pukaar-ui-shots"
        next()
    }
}
