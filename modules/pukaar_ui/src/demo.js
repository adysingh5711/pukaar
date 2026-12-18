.pragma library
// Sample community for the guided tour (Main.qml `demo`): answers every core call with fixture JSON shaped like
// pukaar_core's replies (the same shapes scripts/ui-shots.qml uses). Reads get data; EVERY other method is a
// write and is refused, because Pukaar has no delete and a real write would be permanent and replicated.
// `real` is the user's own my_identity: their key, name and role stay, so "your reports" and "waits for you" light up.

var REFUSED = "error: This is a sample community. Nothing was sent."
var COMMUNITY = "5173".repeat(16)

function rep(c) { return c.repeat(32) }
var keys = { admin: rep("a1"), admin2: rep("ad"), steward: rep("5e"), resident: rep("7e"), r2: rep("72"), gone: rep("6a"), p1: rep("9e"), p2: rep("9f") }
var names = { admin: "Asha Verma", admin2: "Kiran Shah", steward: "Suresh Kumar", resident: "Meera", r2: null, gone: "Ravi Das", p1: null, p2: "Neha Rao" }
var roles = { admin: "Admin", admin2: "Admin", steward: "Steward", resident: "Resident", r2: "Resident" }

// Fixed within each half hour, so the 2 s poll sees the same text and resets no model (Main.qml poll() compares raw replies).
function clock() { return Math.floor(Date.now() / 1800000) * 1800 }

function build(real) {
    var now = clock()
    function h(n) { return now - n * 3600 }
    var K = Object.assign({}, keys, { me: real.key || rep("00") })
    var N = Object.assign({}, names, { me: real.name || null })
    var R = Object.assign({}, roles, { me: real.role || null })
    var isAdmin = real.role === "Admin", resident = real.role === "Resident"
    var supers = real.super_admin ? ["me"] : ["admin"]
    function member(w) { return { key: K[w], fingerprint: K[w].substr(0, 6), name: N[w], super_admin: supers.indexOf(w) >= 0, demotions: [] } }
    function inCommunity(w) { return w !== "me" || !!real.role }

    function loc(code, label, area, extra) {
        return Object.assign({ code: code, label: label, area: area, state: "active", retired: false, retired_reason: "",
            removal_reason: "", removes_at: 0, renamed_from: null, ever_used: true, open_issues: 0 }, extra || {})
    }
    var locations = [loc("W1", "Hand pump by the temple", "Temple square", { open_issues: 2 }),
        loc("W2", "Tank by the school", "School lane"),
        loc("B1", "Bin at the market gate", "Market", { open_issues: 1 }),
        loc("P1", "Drain in lane 4", "", { open_issues: 1 })]
    var retiredP2 = loc("P2", "Lane behind the clinic", "School lane", { retired: true, retired_reason: "Lane closed for construction" })
    function labelOf(code) { var l = locations.concat([retiredP2]).filter(function (x) { return x.code === code })[0]; return l ? l.label : null }

    function progress(by, ts, note, next, eta) {
        return { by: K[by], by_name: N[by], ts: h(ts), note: note, next_step: next, eta_h: eta, due_ts: eta ? h(ts) + eta * 3600 : 0 }
    }
    function issue(n, status, stage, code, cat, text, rep_, o) {
        return Object.assign({ id: String(n).repeat(64).substr(0, 64), status: status, stage: stage, category: cat, location: code,
            location_label: labelOf(code), location_renamed_from: null, location_retired: code === "P2",
            landmark: "", text: text, progress: null, reporter: K[rep_], reporter_name: N[rep_], claimant: null, confirms: 0,
            reopen_count: 0, reported_ts: h(o.age), acked_ts: null, claimed_ts: null, ack_overdue: false, fix_overdue: false, awaiting_48h: false,
            former: false }, o)
    }
    // Planted for the viewer: #1 is theirs (Reported); a Resident also has #4 waiting for their confirmation.
    var issues = [
        issue(1, "Open", "Reported", "W1", "Water", "The hand pump gives no water. It has been dry since this morning.", "me", { age: 5 }),
        issue(2, "Acknowledged", "Reported", "B1", "Garbage", "Bin overflowing onto the road since Monday.", "r2",
              { age: 30, acked_ts: h(20), progress: progress("steward", 20, "Seen, truck booked.", "", 48) }),
        issue(3, "InProgress", "In progress", "P1", "Drainage", "The drain is blocked. When it rains, water runs into the houses.", "resident",
              { age: 20, acked_ts: h(18), progress: progress("steward", 6, "Crew cleared half the drain.", "Finish the rest tomorrow", 48) }),
        issue(4, "AwaitingConfirmation", "Fix claimed, awaiting confirmation", "W1", "Water", "Tap at the temple pump leaks all night.", resident ? "me" : "resident",
              { age: 50, acked_ts: h(44), claimed_ts: h(8), claimant: K.steward, progress: progress("steward", 8, "Washer replaced.", "", 0) }),
        issue(5, "ConfirmedResolved", "Resolved", "W2", "Water", "Tank lid missing.", "r2",
              { age: 100, acked_ts: h(98), claimed_ts: h(70), confirms: 1, progress: progress("steward", 48, "Confirmed by reporter.", "", 0) }),
        issue(6, "ClosedWontfix", "Closed: won't fix", "P2", "Streetlight", "Light out behind the clinic.", "resident",
              { age: 200, acked_ts: h(190), progress: progress("admin", 100, "Lane is closed for construction.", "", 0) }),
        issue(7, "Duplicate", "Closed: duplicate", "other", "Garbage", "Bin at the market gate is full.", "r2",
              { age: 28, landmark: "Opposite the market gate", progress: progress("steward", 25, "Same as the B1 report.", "", 0) }),
        issue(8, "ConfirmedResolved", "Resolved", "B1", "Garbage", "Old bin broken.", "resident",
              { age: 1300, acked_ts: h(1260), claimed_ts: h(1100), confirms: 1, reopen_count: 1, progress: progress("steward", 1080, "New bin installed.", "", 0) })
    ]

    function ev(n, kind, w, age, body, o) {
        return Object.assign({ id: String(n).repeat(64).substr(0, 64), kind: kind, author: K[w], author_name: N[w], ts: h(age),
            body: body, rejected: null, anchored_tx: null, anchored_by: null, anchored_by_name: null, former: false }, o || {})
    }
    function timeline(id) {
        var i = issues.filter(function (x) { return x.id === id })[0]
        if (!i) return null
        var who = Object.keys(K).filter(function (w) { return K[w] === i.reporter })[0]
        var events = [ev("e0", "report", who, (now - i.reported_ts) / 3600, i.text)]
        if (i.acked_ts) events.push(ev("e1", "acknowledge", "steward", (now - i.acked_ts) / 3600, "Seen. Plumber on Thursday."))
        if (i.status === "AwaitingConfirmation") events.push(ev("e2", "update", "steward", 30, "Ordered a new washer.",
            { anchored_tx: "ab12".repeat(16), anchored_by: K.admin, anchored_by_name: N.admin }),
            ev("e3", "claim_resolved", "steward", 8, "Washer replaced."))
        return { issue: i, events: events }
    }

    var people = ["admin", "admin2", "steward", "resident", "r2"].concat(real.role ? ["me"] : [])
    function memberOut(w) { return Object.assign(member(w), { role: R[w] }) }
    var revoked = [Object.assign(member("gone"), { by: K.admin, by_name: N.admin, ts: h(30), reason: "Left the camp." })]
    var info = {
        community: COMMUNITY, name: "Dhun Camp (sample)", categories: ["Water", "Garbage", "Drainage", "Streetlight", "other"],
        locations: locations, retired_locations: [retiredP2], removed_locations: [],
        place_log: ["W1", "W2", "B1", "P1", "P2"].map(function (c, n) {
            return { ts: h(1400 + n), by: K.admin, by_name: N.admin, code: c, label: labelOf(c), kind: "added", reason: "" }
        }),
        members: people.map(memberOut), pending: isAdmin ? [member("p1"), member("p2")] : [],
        revoked: revoked, super_admins: supers.map(member), notices: [], rejected: [], sla_ack_h: 24, sla_fix_h: 72, events: 42, forks: 0, forked_authors: [],
        chain: { block: 48213, ok: true, error: null, missing: false, read_ms: (now - 90) * 1000 },
        storage: { pending: 0, error: null, ready: true },
        last_anchor: { ts: h(3), tx: "pda:Public/9f2c", by: K.steward, by_name: N.steward, events_covered: 33, reproducible: true }
    }

    // Meetings: all hours or days away, so Main.qml checkReminders (lead_min) never fires on sample data.
    function meet(id, status, w, mine, hours, len, desc, extra) {
        var s = (now + hours * 3600) * 1000, you = { with: K.me, name: N.me, you: true }
        var other = { with: K[w], name: N[w], you: false }
        return Object.assign({ id: id, status: status, you: mine ? "requester" : "invitee", my_answer: mine ? "accepted" : "pending",
            organizer: mine ? you : other, invitees: [mine ? Object.assign({ state: "accepted" }, other) : Object.assign({ state: "pending" }, you)],
            start_ms: s, end_ms: s + len * 60000, desc: desc, clashes: { mine: [], theirs: [] }, log: [] }, extra || {})
    }
    var meets = { share: true, lead_min: 10, meetings: [
        meet("m1", "proposed", "admin2", false, 26, 30, "Ward walk: Lane 4 drain"),
        meet("m2", "confirmed", "steward", true, 50, 30, "Pump check at W1"),
        meet("m3", "confirmed", "resident", true, -30, 15, "", { my_answer: "accepted" }),
        meet("m4", "cancelled", "steward", true, -60, 30, "Cancelled: tank visit", { cancelled_by_you: true })],
        backup: { cid: "zDvZRwzmAkX7cUbqZ4qL2pSn9Tjw", at_ms: h(2) * 1000, pointer: { state: "included" } } }

    function msg(mins, mine, text, w) {
        return { from_self: mine, content: text, ts_ms: (now - mins * 60) * 1000, old: false, queued: false,
            sender_key: w ? K[w] : null, sender_name: w ? N[w] : null }
    }
    var group = rep("c0")
    var chats = {}
    chats[K.resident] = [msg(140, false, "Hi, the tap at the temple pump is dripping again."),
        msg(139, false, "It started after the rain last night."),
        msg(120, true, "Thanks, Meera. Suresh replaced the washer, so I will ask him to look again."),
        msg(25, false, "The drain is clear. I will look at the tap again tonight.")]
    chats[group] = [msg(300, false, "The new washer is in at W1.", "steward"),
        msg(290, false, "Good. Can we test the tank by the school tomorrow?", "admin2"),
        msg(280, true, "Yes, 10:00 works for me."),
        msg(12, false, "I will bring the spare tank lid.", "steward")]
    chats[K.steward] = [msg(1500, true, "The bin at the market gate is full again."), msg(1490, false, "Truck booked for tomorrow morning.")]
    function thread(key, name, extra) {
        var m = chats[key], last = m[m.length - 1]
        return Object.assign({ key: key, name: name, preview: (last.sender_name ? last.sender_name.split(" ")[0] + ": " : "") + last.content,
            last_ms: last.ts_ms, queued: 0, history_only: false, has_address: true, unread: false }, extra || {})
    }
    var threads = { unread: true, known: [K.resident, K.steward, K.admin2], chat: { ok: true, status: { delivery: "online" } },
        threads: [thread(group, "Water team", { group: true, members: 3, pending: 0, unread: true }),
                  thread(K.resident, N.resident), thread(K.steward, N.steward)] }

    function project(id, name, tag, w, links, extra) {
        return Object.assign({ id: id.repeat(32), name: name, tagline: tag, description: "", repo: "", links: links, about: "", readme: "",
            image: null, image_url: null, image_cid: null, fetched_ms: 0, fetch_error: null, author: K[w], author_name: N[w], account: "acct", own: false }, extra || {})
    }
    var showcase = { community: "Dhun Camp (sample)", mine: 0, max: 6, can_add: !!real.role, saving: false, error: null, why: null, projects: [
        project("a", "Pump log", "A log of every pump repair in the camp, with the parts used.", "admin", [["code", "https://github.com/asha/pump-log"]]),
        project("b", "Bosphorus", "Lending market with isolated markets and private owners.", "resident", [["code", "https://github.com/meera/bosphorus"]]),
        project("c", "Awaaz", "Anonymous voice speak-up rooms. No accounts, no servers.", "resident", [["slides", "https://slides.example.org/awaaz"]])] }

    function profile(key) {
        var w = Object.keys(K).filter(function (x) { return K[x] === key })[0] || "resident"
        var role = R[w] || null, full = role !== "Steward"
        return { key: K[w], fingerprint: K[w].substr(0, 6), own: w === "me", name: N[w], role: role, super_admin: supers.indexOf(w) >= 0, private: false,
            name_signed_by_admin: role === "Steward", removed: w === "gone", granted_at_ms: (now - 40 * 86400) * 1000, state: "ready",
            pointer: "on_chain", announced_version: null,
            bio: full ? "I live near the water tank and help with the pump." : "", experience: full ? "Ten years as a plumber." : "", socials: [] }
    }

    return { now: now, K: K, N: N, info: info, issues: issues, timeline: timeline, meets: meets, chats: chats, threads: threads,
             group: group, showcase: showcase, profile: profile, supers: supers }
}

function reply(method, args, real) {
    var d = build(real || {}), a = args || []
    switch (method) {
    case "community_info": return d.info
    case "list_issues": return d.issues
    case "issue_timeline": return d.timeline(a[0])
    case "meet_list": return d.meets
    case "meet_slots": return { shared: true, slots: [], theirs: [] }
    case "meet_check": return { mine: [], theirs: [] }
    case "chat_threads": return d.threads
    case "chat_messages": return { messages: d.chats[a[0]] || [] }
    case "chat_mark_read": return { ok: true }
    case "chat_group_info": return { ok: true, name: "Water team", history_only: false, mover: null, fallback: false, next: null,
        members: [{ key: d.K.me, name: d.N.me, me: true, pending: false }, { key: d.K.steward, name: d.N.steward, me: false, pending: false },
                  { key: d.K.admin2, name: d.N.admin2, me: false, pending: false }] }
    case "member_profile": return d.profile(a[0])
    case "showcase_list": return d.showcase
    case "checkpoint_now": return { heads: [[d.K.admin, 12]], heads_root: "c0ffee".repeat(10) + "abcd", n_events: 42, signer: d.K.admin,
        sig: "5a".repeat(64), spel: "spel anchor --site-id " + COMMUNITY + " --heads-root … --payer <YOUR_PUBLIC_ACCOUNT>" }
    }
    return REFUSED   // every other method writes (or exports a secret): never succeeds on the sample community
}
