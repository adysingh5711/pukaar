//! The showcase file: the projects of one member, at most `MAX_PROJECTS`.
//!
//! `showcase.json` is one file per (community, author), like `profile.json`: the body is sealed under the community key of
//! `key_epoch` (no content key, no admin wraps, so only members read it) and the author signs the header with
//! ed25519. A higher version replaces an older one. The file goes to Storage, its CID goes over Delivery in a
//! `Wire::ShowcaseAnnounce` (a `profile::Announce` under `ANNOUNCE_DOMAIN`). No chain pointer: a reader takes a
//! file only from an active member whose chain `Member.pukaar_key` signed it (`fetch`).
//!
//! The cover of a project is a separate plain blob (it is public on GitHub anyway), named by CID and SHA-256.
//! The GitHub text and the cover are fetched once by the author (`fetch_github`), never by the readers.

use crate::profile::{decrypt, encrypt, Key};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::BTreeMap;

pub const SCHEMA: &str = "pukaar.showcase/1";
pub const ANNOUNCE_DOMAIN: &[u8] = b"pukaar.showcase.announce/1\0";
pub const MAX_PROJECTS: usize = 6;
pub const MAX_NAME: usize = 80;
pub const MAX_TAGLINE: usize = 140;
pub const MAX_DESCRIPTION: usize = 1000;
pub const MAX_LINKS: usize = 6;
pub const MAX_URL: usize = 200;
pub const MAX_ABOUT: usize = 350;
/// Bytes, not characters: the README is the bulk of the file.
pub const MAX_README: usize = 4000;
pub const MAX_IMAGE: usize = 200 * 1024;
const MAX_ERROR: usize = 200;
/// What GitHub may send for the repository JSON and the README before we cut it.
pub const MAX_API: usize = 64 * 1024;
/// The order in which the UI shows the links. Files are links only: nothing is uploaded.
pub const LINK_KINDS: [&str; 5] = ["live", "code", "slides", "paper", "files"];
const MIMES: [&str; 3] = ["image/png", "image/jpeg", "image/webp"];

/// (kind, https URL).
pub type Link = (String, String);

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Image {
    pub cid: String,
    /// Hex.
    pub sha256: String,
    pub mime: String,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Project {
    /// 16 random bytes, hex.
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub tagline: String,
    #[serde(default)]
    pub description: String,
    /// "owner/repo", or empty.
    #[serde(default)]
    pub repo: String,
    #[serde(default)]
    pub links: Vec<Link>,
    /// The GitHub description of the repository.
    #[serde(default)]
    pub about: String,
    /// The README as plain text (`clean_readme`).
    #[serde(default)]
    pub readme: String,
    #[serde(default)]
    pub image: Option<Image>,
    /// The member picked `image`: a GitHub fetch keeps it. Absent in files from before custom covers.
    #[serde(default)]
    pub cover_custom: bool,
    #[serde(default)]
    pub fetched_ms: u64,
    #[serde(default)]
    pub fetch_error: Option<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Body {
    pub projects: Vec<Project>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Envelope {
    pub schema: String,
    pub community_id: String,
    /// The LEZ account of the author.
    pub user: String,
    pub pukaar_key: String,
    pub version: u64,
    pub key_epoch: u64,
    pub nonce: String,
    pub ciphertext: String,
    pub sig_ed: String,
}

/// A new project id.
pub fn new_id() -> String {
    let mut b = [0u8; 16];
    getrandom::getrandom(&mut b).expect("os rng");
    hex::encode(b)
}

/// One line of text: no control characters, trimmed, at most `max` characters.
fn line(what: &str, t: &str, max: usize) -> Result<String, String> {
    let t: String = t
        .chars()
        .filter(|c| !c.is_control())
        .collect::<String>()
        .trim()
        .to_string();
    if t.chars().count() > max {
        return Err(format!("too long: keep the {what} under {max} characters"));
    }
    Ok(t)
}

/// A text with new lines.
fn text(what: &str, t: &str, max: usize) -> Result<String, String> {
    let t: String = t
        .chars()
        .filter(|c| *c == '\n' || !c.is_control())
        .collect::<String>()
        .trim()
        .to_string();
    if t.chars().count() > max {
        return Err(format!("too long: keep the {what} under {max} characters"));
    }
    Ok(t)
}

fn owner_ok(o: &str) -> bool {
    (1..=39).contains(&o.len()) && o.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-')
}

fn repo_ok(r: &str) -> bool {
    (1..=100).contains(&r.len())
        && r != "."
        && r != ".."
        && r.bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
}

/// `https://github.com/owner/repo.git/tree/main?x` or `owner/repo` -> "owner/repo". Empty input gives empty.
pub fn parse_repo(input: &str) -> Result<String, String> {
    let s = input.trim();
    if s.is_empty() {
        return Ok(String::new());
    }
    let bad = || "give the GitHub repository as github.com/owner/repo".to_string();
    let lower = s.to_ascii_lowercase();
    let s = ["https://", "http://"]
        .iter()
        .find(|p| lower.starts_with(*p))
        .map_or(s, |p| &s[p.len()..]);
    let s = s.split(['?', '#']).next().unwrap_or("");
    let lower = s.to_ascii_lowercase();
    let s = ["www.github.com/", "github.com/"]
        .iter()
        .find(|p| lower.starts_with(*p))
        .map_or(s, |p| &s[p.len()..]);
    let mut parts = s.split('/');
    let (owner, repo) = (parts.next().unwrap_or(""), parts.next().unwrap_or(""));
    let repo = repo.strip_suffix(".git").unwrap_or(repo);
    if !owner_ok(owner) || !repo_ok(repo) {
        return Err(bad());
    }
    Ok(format!("{owner}/{repo}"))
}

/// A link: a known kind and an https URL of printable ASCII, at most `MAX_URL` characters.
pub fn link(kind: &str, url: &str) -> Result<Link, String> {
    let kind = kind.trim().to_ascii_lowercase();
    if !LINK_KINDS.contains(&kind.as_str()) {
        return Err(format!(
            "unknown link kind {kind}: use {}",
            LINK_KINDS.join(", ")
        ));
    }
    let url = url.trim();
    let rest = url.strip_prefix("https://").unwrap_or("");
    if rest.is_empty() || url.len() > MAX_URL || !url.bytes().all(|b| b.is_ascii_graphic()) {
        return Err(format!(
            "a {kind} link needs an https:// address of at most {MAX_URL} characters, no spaces"
        ));
    }
    Ok((kind, url.to_string()))
}

/// The cover type by its first bytes. SVG and everything else is refused.
pub fn sniff(b: &[u8]) -> Option<&'static str> {
    if b.starts_with(b"\x89PNG\r\n\x1a\n") {
        Some("image/png")
    } else if b.starts_with(&[0xFF, 0xD8, 0xFF]) {
        Some("image/jpeg")
    } else if b.len() >= 12 && &b[..4] == b"RIFF" && &b[8..12] == b"WEBP" {
        Some("image/webp")
    } else {
        None
    }
}

/// A cover that the member picked: a local file (a path, `file://` or `~/` allowed) of at most `MAX_IMAGE` bytes,
/// a PNG, JPEG or WebP by its first bytes. The errors go to the form as they are.
pub fn read_cover(path: &str) -> Result<(Vec<u8>, &'static str), String> {
    let path = path.trim();
    let path = path.strip_prefix("file://").unwrap_or(path);
    let path = match path.strip_prefix("~/") {
        Some(rest) => format!("{}/{rest}", std::env::var("HOME").unwrap_or_default()),
        None => path.to_string(),
    };
    let too_big = |n: u64| {
        format!(
            "The image is {} KiB. The limit is {} KiB: pick a smaller image.",
            n.div_ceil(1024),
            MAX_IMAGE / 1024
        )
    };
    let m = std::fs::metadata(&path)
        .ok()
        .filter(std::fs::Metadata::is_file);
    let m = m.ok_or_else(|| {
        format!("No image file at {path}. Type the full path of a PNG, JPEG or WebP file.")
    })?;
    if m.len() > MAX_IMAGE as u64 {
        return Err(too_big(m.len()));
    }
    let b = std::fs::read(&path).map_err(|e| format!("Could not read {path}: {e}"))?;
    if b.len() > MAX_IMAGE {
        return Err(too_big(b.len() as u64));
    }
    let mime = sniff(&b)
        .ok_or("The cover must be a PNG, JPEG or WebP image. SVG and other types are refused.")?;
    Ok((b, mime))
}

/// A README as plain text: no HTML tags, no `![alt](src)` images, no control characters except new lines, at
/// most three new lines in a row, cut to `MAX_README` bytes on a character boundary.
// ponytail: a bare `<` in prose eats the text up to the next `>`. A real Markdown parser if READMEs read badly.
pub fn clean_readme(raw: &[u8]) -> String {
    let s = String::from_utf8_lossy(raw);
    let mut out = String::new();
    let mut rest: &str = &s;
    while let Some(i) = rest.find("![") {
        out.push_str(&rest[..i]);
        let after = &rest[i..];
        match after
            .find("](")
            .and_then(|j| after[j..].find(')').map(|k| j + k + 1))
        {
            Some(end) => rest = &after[end..],
            None => {
                out.push_str(after);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    let mut plain = String::new();
    let mut in_tag = false;
    for c in out.chars() {
        match c {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if in_tag => {}
            '\t' => plain.push(' '),
            '\r' => {}
            c if c == '\n' || !c.is_control() => plain.push(c),
            _ => {}
        }
    }
    while plain.contains("\n\n\n\n") {
        plain = plain.replace("\n\n\n\n", "\n\n\n");
    }
    let plain = plain.trim();
    let mut end = plain.len().min(MAX_README);
    while !plain.is_char_boundary(end) {
        end -= 1;
    }
    plain[..end].trim_end().to_string()
}

/// One project as the author wrote it: every cap, every link, the repository form.
pub fn check_project(p: &Project) -> Result<Project, String> {
    if p.id.len() != 32 || hex::decode(&p.id).is_err() {
        return Err("bad project id".into());
    }
    let name = line("name", &p.name, MAX_NAME)?;
    if name.is_empty() {
        return Err("a project needs a name".into());
    }
    if p.links.len() > MAX_LINKS {
        return Err(format!("too many links: keep them to {MAX_LINKS}"));
    }
    let links = p
        .links
        .iter()
        .map(|(k, u)| link(k, u))
        .collect::<Result<_, _>>()?;
    let readme = p.readme.clone();
    if readme.len() > MAX_README || readme.chars().any(|c| c != '\n' && c.is_control()) {
        return Err("bad README text".into());
    }
    if let Some(i) = &p.image {
        // No CID yet: the cover is on its way to Storage in our own job. A received file must name one (`open`).
        let cid_ok = i.cid.len() <= crate::profile::MAX_CID
            && i.cid.bytes().all(|b| b.is_ascii_alphanumeric());
        if !cid_ok
            || i.sha256.len() != 64
            || hex::decode(&i.sha256).is_err()
            || !MIMES.contains(&i.mime.as_str())
        {
            return Err("bad cover image".into());
        }
    }
    let repo = parse_repo(&p.repo)?;
    Ok(Project {
        id: p.id.to_ascii_lowercase(),
        name,
        tagline: line("tagline", &p.tagline, MAX_TAGLINE)?,
        description: text("description", &p.description, MAX_DESCRIPTION)?,
        repo,
        links,
        about: line("GitHub description", &p.about, MAX_ABOUT)?,
        readme,
        image: p.image.clone(),
        cover_custom: p.cover_custom && p.image.is_some(),
        fetched_ms: p.fetched_ms,
        fetch_error: p
            .fetch_error
            .as_deref()
            .map(|e| line("error", e, MAX_ERROR))
            .transpose()?,
    })
}

/// The whole list: at most `MAX_PROJECTS`, each one valid, no id twice. Run on save and on receive.
pub fn check(b: &Body) -> Result<Body, String> {
    if b.projects.len() > MAX_PROJECTS {
        return Err(format!("at most {MAX_PROJECTS} projects"));
    }
    let projects: Vec<Project> = b
        .projects
        .iter()
        .map(check_project)
        .collect::<Result<_, _>>()?;
    let mut ids: Vec<&str> = projects.iter().map(|p| p.id.as_str()).collect();
    ids.sort_unstable();
    ids.dedup();
    if ids.len() != projects.len() {
        return Err("a project id is used twice".into());
    }
    Ok(Body { projects })
}

fn unhex<const N: usize>(s: &str) -> Result<[u8; N], String> {
    hex::decode(s)
        .ok()
        .and_then(|b| b.try_into().ok())
        .ok_or_else(|| format!("bad {N}-byte hex field"))
}

fn sig_message(e: &Envelope) -> Result<Vec<u8>, String> {
    let ct = hex::decode(&e.ciphertext).map_err(|_| "bad ciphertext hex")?;
    Ok([
        e.schema.as_bytes(),
        &[0],
        &unhex::<32>(&e.community_id)?,
        &unhex::<32>(&e.user)?,
        &unhex::<32>(&e.pukaar_key)?,
        &e.version.to_be_bytes(),
        &e.key_epoch.to_be_bytes(),
        &unhex::<24>(&e.nonce)?,
        &Sha256::digest(ct),
    ]
    .concat())
}

/// Seal the list under the community key of `key_epoch` and sign it.
pub fn build(
    author: &SigningKey,
    community_id: &Key,
    user: &Key,
    version: u64,
    key_epoch: u64,
    body: &Body,
    community_key: &Key,
) -> Result<Envelope, String> {
    let body = check(body)?;
    let boxed = encrypt(community_key, &serde_json::to_vec(&body).expect("json"));
    let mut e = Envelope {
        schema: SCHEMA.into(),
        community_id: hex::encode(community_id),
        user: hex::encode(user),
        pukaar_key: hex::encode(author.verifying_key().to_bytes()),
        version,
        key_epoch,
        nonce: hex::encode(&boxed[..24]),
        ciphertext: hex::encode(&boxed[24..]),
        sig_ed: String::new(),
    };
    e.sig_ed = hex::encode(author.sign(&sig_message(&e)?).to_bytes());
    Ok(e)
}

pub fn to_bytes(e: &Envelope) -> Vec<u8> {
    serde_json::to_vec(e).expect("json")
}

pub fn from_bytes(b: &[u8]) -> Result<Envelope, String> {
    let e: Envelope = serde_json::from_slice(b).map_err(|e| format!("bad showcase: {e}"))?;
    if e.schema != SCHEMA {
        return Err(format!("unsupported showcase schema {}", e.schema));
    }
    Ok(e)
}

pub fn verify(e: &Envelope) -> Result<(), String> {
    let vk = VerifyingKey::from_bytes(&unhex(&e.pukaar_key)?).map_err(|_| "bad author key")?;
    let sig = Signature::from_bytes(&unhex(&e.sig_ed)?);
    vk.verify_strict(&sig_message(e)?, &sig)
        .map_err(|_| "bad showcase signature".to_string())
}

/// Check the signature, open the body with the community key of its epoch, and check every cap again.
pub fn open(e: &Envelope, community_keys: &BTreeMap<u64, Key>) -> Result<Body, String> {
    verify(e)?;
    let sk = community_keys
        .get(&e.key_epoch)
        .ok_or_else(|| format!("no community key for epoch {}", e.key_epoch))?;
    let boxed = [
        hex::decode(&e.nonce).map_err(|_| "bad nonce hex")?,
        hex::decode(&e.ciphertext).map_err(|_| "bad ciphertext hex")?,
    ]
    .concat();
    let body: Body = serde_json::from_slice(&decrypt(sk, &boxed)?)
        .map_err(|e| format!("bad showcase body: {e}"))?;
    if body
        .projects
        .iter()
        .any(|p| p.image.as_ref().is_some_and(|i| i.cid.is_empty()))
    {
        return Err("bad cover image".into());
    }
    check(&body)
}

/// One HTTP GET: (url, Accept header, most bytes to read). The module uses `github::get`, tests a fake.
pub type Get<'a> = &'a dyn Fn(&str, &str, usize) -> Result<Vec<u8>, String>;

/// What `fetch_github` found. `None` is a step that failed: the project keeps what it had. `error` is the first
/// failure: the project is saved anyway.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Fetch {
    pub about: Option<String>,
    pub readme: Option<String>,
    /// The bytes and the type of the GitHub card.
    pub image: Option<(Vec<u8>, &'static str)>,
    pub error: Option<String>,
}

/// The GitHub description, the README and the generated card of "owner/repo". Fixed hosts, URLs built here from
/// a checked `repo`. A failed step is noted and the next one still runs.
pub fn fetch_github(get: Get, repo: &str) -> Fetch {
    let mut f = Fetch::default();
    let Ok(repo) = parse_repo(repo) else {
        f.error = Some("not a GitHub repository".into());
        return f;
    };
    let fail = |f: &mut Fetch, e: String| {
        f.error.get_or_insert(e.chars().take(MAX_ERROR).collect());
    };
    match get(
        &format!("https://api.github.com/repos/{repo}"),
        "application/vnd.github+json",
        MAX_API,
    )
    .and_then(|b| {
        serde_json::from_slice::<serde_json::Value>(&b)
            .map_err(|_| "GitHub sent no repository data".to_string())
    }) {
        Ok(v) => {
            f.about = Some(
                v["description"]
                    .as_str()
                    .map(|d| {
                        d.chars()
                            .filter(|c| !c.is_control())
                            .take(MAX_ABOUT)
                            .collect::<String>()
                            .trim()
                            .to_string()
                    })
                    .unwrap_or_default(),
            )
        }
        Err(e) => fail(&mut f, format!("GitHub: {e}")),
    }
    match get(
        &format!("https://api.github.com/repos/{repo}/readme"),
        "application/vnd.github.raw",
        MAX_API,
    ) {
        Ok(b) => f.readme = Some(clean_readme(&b)),
        Err(e) => fail(&mut f, format!("README: {e}")),
    }
    match get(
        &format!("https://opengraph.githubassets.com/1/{repo}"),
        "image/png,image/jpeg,image/webp",
        MAX_IMAGE + 1,
    ) {
        Ok(b) if b.len() > MAX_IMAGE => fail(&mut f, "cover: over 200 KiB".into()),
        Ok(b) => match sniff(&b) {
            Some(mime) => f.image = Some((b, mime)),
            None => fail(&mut f, "cover: not a PNG, JPEG or WebP image".into()),
        },
        Err(e) => fail(&mut f, format!("cover: {e}")),
    }
    f
}

/// The one file of `covers` that is not a CID: the image picked in the form, before it is saved.
const PREVIEW: &str = "preview-";

/// Where the page may load covers from: `covers` in the installed `pukaar_ui`. Basecamp's QML sandbox opens local
/// files only under the plugin's own folder (no data: URIs, nothing else on disk), and the core's data dir is
/// `<user dir>/module_data/pukaar_core/<instance>`, so the plugin is `<user dir>/plugins/pukaar_ui`. None when that
/// folder is not there (a test, another host): the page then shows the monogram.
pub fn covers_dir(data_dir: &std::path::Path) -> Option<std::path::PathBuf> {
    let ui = data_dir
        .ancestors()
        .nth(3)?
        .join("plugins")
        .join("pukaar_ui");
    ui.is_dir().then(|| ui.join("covers"))
}

/// Put the covers named by `cids` in `dir` and remove every other file there but the preview, so a reinstalled UI
/// (an empty folder) gets them again. `bytes` gives a cover that is missing, already checked against its SHA-256;
/// only a PNG, JPEG or WebP of at most `MAX_IMAGE` is written, under a CID that cannot name another path.
/// Returns the CIDs that are on disk.
pub fn sync_covers(
    dir: &std::path::Path,
    cids: &[&str],
    bytes: impl Fn(&str) -> Option<Vec<u8>>,
) -> Vec<String> {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        let n = e.file_name().to_string_lossy().into_owned();
        if !n.starts_with(PREVIEW) && !cids.contains(&n.as_str()) {
            let _ = std::fs::remove_file(e.path());
        }
    }
    let ok =
        |c: &str| !c.is_empty() && c.len() <= 128 && c.bytes().all(|b| b.is_ascii_alphanumeric());
    let put = |c: &str| {
        let b = bytes(c).filter(|b| b.len() <= MAX_IMAGE && sniff(b).is_some());
        b.is_some_and(|b| {
            std::fs::create_dir_all(dir).is_ok()
                && crate::persist::write_atomic(&dir.join(c), &b).is_ok()
        })
    };
    cids.iter()
        .copied()
        .filter(|c| ok(c) && (dir.join(c).is_file() || put(c)))
        .map(str::to_string)
        .collect()
}

/// A file picked in the form, before it is saved: `read_cover` (its errors go to the form as they are), then a copy in
/// `dir` as the one preview, whose name changes with the bytes (the page caches an image by its URL). Gives that name.
pub fn preview_cover(dir: &std::path::Path, path: &str) -> Result<String, String> {
    let (b, _) = read_cover(path)?;
    let name = format!("{PREVIEW}{}", &hex::encode(Sha256::digest(&b))[..16]);
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().starts_with(PREVIEW) {
            let _ = std::fs::remove_file(e.path());
        }
    }
    std::fs::create_dir_all(dir)
        .and_then(|()| crate::persist::write_atomic(&dir.join(&name), &b))
        .map_err(|e| format!("Could not show the image: {e}"))?;
    Ok(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sk(n: u8) -> SigningKey {
        SigningKey::from_bytes(&[n; 32])
    }

    fn project(name: &str) -> Project {
        Project {
            id: new_id(),
            name: name.into(),
            tagline: "a tag".into(),
            repo: "github.com/asha/tap".into(),
            links: vec![("live".into(), "https://tap.dev".into())],
            ..Default::default()
        }
    }

    #[test]
    fn repo_urls_are_parsed_and_the_rest_refused() {
        for (i, want) in [
            ("https://github.com/asha/tap", "asha/tap"),
            ("github.com/asha/tap.git", "asha/tap"),
            (
                "HTTP://WWW.GitHub.com/Asha-1/my.repo_x/tree/main/src?tab=1#x",
                "Asha-1/my.repo_x",
            ),
            ("asha/tap", "asha/tap"),
            ("", ""),
        ] {
            assert_eq!(parse_repo(i).unwrap(), want, "{i}");
        }
        for i in [
            "gitlab.com/a/b",
            "github.com/a",
            "github.com/a b/c",
            "github.com/a_b/c",
            "github.com/a/..",
            &format!("github.com/{}/c", "o".repeat(40)),
            "github.com/a/c%2F",
        ] {
            assert!(parse_repo(i).is_err(), "{i}");
        }
    }

    #[test]
    fn links_are_https_ascii_and_capped() {
        assert_eq!(
            link(" Slides ", "https://x.io/a").unwrap(),
            ("slides".into(), "https://x.io/a".into())
        );
        for (k, u) in [
            ("live", "http://x.io"),
            ("demo", "https://x.io"),
            ("live", "https://"),
            ("live", "https://a b"),
            ("live", "https://é.io"),
            ("live", &format!("https://{}", "a".repeat(MAX_URL))),
        ] {
            assert!(link(k, u).is_err(), "{k} {u}");
        }
    }

    #[test]
    fn readme_is_plain_text_and_capped() {
        let raw = "# Tap\r\n<p align=\"center\"><img src=x></p>\n![logo](a.png) Fixes \u{7}taps.\n\n\n\n\nDone\t!";
        assert_eq!(
            clean_readme(raw.as_bytes()),
            "# Tap\n\n Fixes taps.\n\n\nDone !"
        );
        let long = clean_readme("ह".repeat(3000).as_bytes());
        assert!(long.len() <= MAX_README && long.len() > MAX_README - 3);
        assert_eq!(clean_readme(b"![broken"), "![broken");
    }

    #[test]
    fn images_are_sniffed_by_magic_bytes() {
        assert_eq!(sniff(b"\x89PNG\r\n\x1a\nrest"), Some("image/png"));
        assert_eq!(sniff(&[0xFF, 0xD8, 0xFF, 0xE0]), Some("image/jpeg"));
        assert_eq!(sniff(b"RIFF\0\0\0\0WEBPVP8 "), Some("image/webp"));
        assert_eq!(sniff(b"<svg xmlns=\"http://www.w3.org/2000/svg\"/>"), None);
    }

    #[test]
    fn caps_hold_on_save_and_on_receive() {
        assert!(check(&Body {
            projects: (0..MAX_PROJECTS + 1).map(|_| project("p")).collect()
        })
        .is_err());
        let p = project("Tap");
        assert_eq!(
            check(&Body {
                projects: vec![p.clone()]
            })
            .unwrap()
            .projects[0]
                .repo,
            "asha/tap"
        );
        assert!(
            check(&Body {
                projects: vec![p.clone(), p.clone()]
            })
            .is_err(),
            "same id twice"
        );
        for bad in [
            Project {
                name: " ".into(),
                ..p.clone()
            },
            Project {
                name: "n".repeat(MAX_NAME + 1),
                ..p.clone()
            },
            Project {
                tagline: "t".repeat(MAX_TAGLINE + 1),
                ..p.clone()
            },
            Project {
                description: "d".repeat(MAX_DESCRIPTION + 1),
                ..p.clone()
            },
            Project {
                links: vec![("live".into(), "https://a.io".into()); MAX_LINKS + 1],
                ..p.clone()
            },
            Project {
                readme: "r".repeat(MAX_README + 1),
                ..p.clone()
            },
            Project {
                image: Some(Image {
                    cid: "../x".into(),
                    sha256: "0".repeat(64),
                    mime: "image/png".into(),
                }),
                ..p.clone()
            },
            Project {
                image: Some(Image {
                    cid: "zb1".into(),
                    sha256: "0".repeat(64),
                    mime: "image/svg+xml".into(),
                }),
                ..p.clone()
            },
            Project {
                id: "xyz".into(),
                ..p.clone()
            },
        ] {
            assert!(check_project(&bad).is_err(), "{bad:?}");
        }
    }

    #[test]
    fn seal_open_and_tamper() {
        let keys = BTreeMap::from([(1, [7u8; 32])]);
        let body = Body {
            projects: vec![project("Tap")],
        };
        let e = build(&sk(2), &[0xAA; 32], &[0xBB; 32], 3, 1, &body, &keys[&1]).unwrap();
        let e = from_bytes(&to_bytes(&e)).unwrap();
        assert_eq!(open(&e, &keys).unwrap(), check(&body).unwrap());
        assert!(
            open(&e, &BTreeMap::from([(1, [8u8; 32])])).is_err(),
            "wrong community key"
        );
        assert!(open(&e, &BTreeMap::new()).is_err(), "no community key");
        let no_cid = Image {
            cid: String::new(),
            sha256: "0".repeat(64),
            mime: "image/png".into(),
        };
        let pending = build(
            &sk(2),
            &[0xAA; 32],
            &[0xBB; 32],
            3,
            1,
            &Body {
                projects: vec![Project {
                    image: Some(no_cid),
                    ..project("Tap")
                }],
            },
            &keys[&1],
        )
        .unwrap();
        assert!(
            open(&pending, &keys).is_err(),
            "a received cover names its CID"
        );
        for t in [
            Envelope {
                version: 4,
                ..e.clone()
            },
            Envelope {
                user: hex::encode([0xCC; 32]),
                ..e.clone()
            },
            Envelope {
                pukaar_key: hex::encode(sk(3).verifying_key().to_bytes()),
                ..e.clone()
            },
        ] {
            assert!(verify(&t).is_err());
        }
        let mut j: serde_json::Value = serde_json::from_slice(&to_bytes(&e)).unwrap();
        j["schema"] = "pukaar.showcase/2".into();
        assert!(from_bytes(&serde_json::to_vec(&j).unwrap()).is_err());
        // A profile announce does not pass as a showcase announce, and the other way round.
        let a = crate::profile::Announce::sign_in(
            ANNOUNCE_DOMAIN,
            &sk(2),
            [0xAA; 32],
            3,
            "zb1",
            [1; 32],
        );
        assert!(a.verify_in(ANNOUNCE_DOMAIN).is_ok() && a.verify().is_err());
    }

    #[test]
    fn a_full_showcase_stays_far_under_the_fallback_cap() {
        let full = Project {
            name: "n".repeat(MAX_NAME),
            tagline: "t".repeat(MAX_TAGLINE),
            description: "d".repeat(MAX_DESCRIPTION),
            links: vec![
                (
                    "files".into(),
                    format!("https://{}", "u".repeat(MAX_URL - 8))
                );
                MAX_LINKS
            ],
            about: "a".repeat(MAX_ABOUT),
            readme: "r".repeat(MAX_README),
            image: Some(Image {
                cid: "z".repeat(60),
                sha256: "0".repeat(64),
                mime: "image/webp".into(),
            }),
            fetch_error: Some("e".repeat(MAX_ERROR)),
            ..project("x")
        };
        let body = Body {
            projects: (0..MAX_PROJECTS)
                .map(|_| Project {
                    id: new_id(),
                    ..full.clone()
                })
                .collect(),
        };
        let n = to_bytes(&build(&sk(2), &[0xAA; 32], &[0xBB; 32], 1, 1, &body, &[7; 32]).unwrap())
            .len();
        assert!(n < crate::sync::MAX_FALLBACK / 2, "{n} bytes");
    }

    #[test]
    fn a_picked_cover_is_read_checked_and_capped() {
        let dir = std::env::temp_dir().join(format!("pukaar-cover-{}", new_id()));
        std::fs::create_dir_all(&dir).unwrap();
        let png = [&b"\x89PNG\r\n\x1a\n"[..], &[0; 10]].concat();
        let at = |name: &str, b: &[u8]| {
            let p = dir.join(name);
            std::fs::write(&p, b).unwrap();
            p.display().to_string()
        };
        assert_eq!(
            read_cover(&format!("file://{}", at("a.png", &png))).unwrap(),
            (png.clone(), "image/png")
        );
        assert!(read_cover(&at("a.svg", b"<svg/>"))
            .unwrap_err()
            .contains("PNG, JPEG or WebP"));
        let big = [&png[..], &vec![0; MAX_IMAGE]].concat();
        assert_eq!(
            read_cover(&at("big.png", &big)).unwrap_err(),
            "The image is 201 KiB. The limit is 200 KiB: pick a smaller image."
        );
        assert!(read_cover(&dir.join("none.png").display().to_string())
            .unwrap_err()
            .starts_with("No image file at"));
        assert!(
            read_cover(&dir.display().to_string())
                .unwrap_err()
                .starts_with("No image file at"),
            "a folder"
        );
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn covers_go_to_the_plugin_folder_and_the_rest_is_pruned() {
        let user = std::env::temp_dir().join(format!("pukaar-covers-{}", new_id()));
        let data = user.join("module_data/pukaar_core/abc123");
        std::fs::create_dir_all(&data).unwrap();
        assert_eq!(covers_dir(&data), None, "no installed UI");
        std::fs::create_dir_all(user.join("plugins/pukaar_ui")).unwrap();
        let dir = covers_dir(&data).unwrap();
        assert_eq!(dir, user.join("plugins/pukaar_ui/covers"));
        let png = [&b"\x89PNG\r\n\x1a\n"[..], &[1; 10]].concat();
        let bytes = |c: &str| match c {
            "zSvg" => Some(b"<svg/>".to_vec()),
            "zBig" => Some([&png[..], &vec![0; MAX_IMAGE]].concat()),
            "zGone" => None,
            _ => Some(png.clone()),
        };
        let picked = dir.parent().unwrap().join("pick.png");
        std::fs::write(&picked, &png).unwrap();
        let preview = preview_cover(&dir, &picked.display().to_string()).unwrap();
        assert!(preview_cover(&dir, "/no/such.png")
            .unwrap_err()
            .starts_with("No image file at"));
        std::fs::write(dir.join("zOld"), &png).unwrap();
        let on_disk = sync_covers(&dir, &["zA", "zSvg", "zBig", "zGone", "../x", "zA"], bytes);
        assert_eq!(on_disk, ["zA", "zA"]);
        assert_eq!(std::fs::read(dir.join("zA")).unwrap(), png);
        let mut left: Vec<String> = std::fs::read_dir(&dir)
            .unwrap()
            .map(|e| e.unwrap().file_name().into_string().unwrap())
            .collect();
        left.sort();
        assert_eq!(
            left,
            [preview.clone(), "zA".into()],
            "zOld pruned, the preview kept"
        );
        std::fs::write(&picked, [&png[..], b"2"].concat()).unwrap();
        let next = preview_cover(&dir, &picked.display().to_string()).unwrap();
        assert!(
            next != preview && !dir.join(&preview).exists() && dir.join(next).exists(),
            "one preview, renamed with its bytes"
        );
        std::fs::remove_dir_all(&user).unwrap();
    }

    #[test]
    fn a_file_from_before_custom_covers_still_verifies_and_opens() {
        let keys = BTreeMap::from([(1, [7u8; 32])]);
        let img = Image {
            cid: "zb1".into(),
            sha256: "0".repeat(64),
            mime: "image/png".into(),
        };
        let mut e = build(
            &sk(2),
            &[0xAA; 32],
            &[0xBB; 32],
            1,
            1,
            &Body {
                projects: vec![Project {
                    image: Some(img),
                    ..project("Tap")
                }],
            },
            &keys[&1],
        )
        .unwrap();
        // The body as an older version wrote it: no `cover_custom`.
        let boxed = [
            hex::decode(&e.nonce).unwrap(),
            hex::decode(&e.ciphertext).unwrap(),
        ]
        .concat();
        let mut j: serde_json::Value =
            serde_json::from_slice(&decrypt(&keys[&1], &boxed).unwrap()).unwrap();
        j["projects"][0]
            .as_object_mut()
            .unwrap()
            .remove("cover_custom")
            .unwrap();
        let boxed = encrypt(&keys[&1], &serde_json::to_vec(&j).unwrap());
        (e.nonce, e.ciphertext) = (hex::encode(&boxed[..24]), hex::encode(&boxed[24..]));
        e.sig_ed = hex::encode(sk(2).sign(&sig_message(&e).unwrap()).to_bytes());
        let p = open(&from_bytes(&to_bytes(&e)).unwrap(), &keys)
            .unwrap()
            .projects
            .remove(0);
        assert!(p.image.is_some() && !p.cover_custom);
        // A custom flag without an image means nothing.
        assert!(
            !check_project(&Project {
                cover_custom: true,
                ..project("Tap")
            })
            .unwrap()
            .cover_custom
        );
    }

    #[test]
    fn a_github_fetch_fills_what_it_can_and_names_the_first_failure() {
        let png = [&b"\x89PNG\r\n\x1a\n"[..], &[0; 10]].concat();
        let urls = std::sync::Mutex::new(vec![]);
        let get = |url: &str, _: &str, _: usize| -> Result<Vec<u8>, String> {
            urls.lock().unwrap().push(url.to_string());
            match url {
                u if u.ends_with("/readme") => Err("404".into()),
                u if u.starts_with("https://api.github.com/") => {
                    Ok(br#"{"description":"Fixes taps"}"#.to_vec())
                }
                _ => Ok(png.clone()),
            }
        };
        let f = fetch_github(&get, "https://github.com/asha/tap.git");
        assert_eq!(
            (f.about.as_deref(), f.readme.as_deref(), f.error.as_deref()),
            (Some("Fixes taps"), None, Some("README: 404"))
        );
        assert_eq!(f.image.unwrap().1, "image/png");
        assert_eq!(
            *urls.lock().unwrap(),
            [
                "https://api.github.com/repos/asha/tap",
                "https://api.github.com/repos/asha/tap/readme",
                "https://opengraph.githubassets.com/1/asha/tap"
            ]
        );
        let svg = |_: &str, _: &str, _: usize| Ok(b"<svg/>".to_vec());
        assert!(fetch_github(&svg, "asha/tap").image.is_none());
    }
}
