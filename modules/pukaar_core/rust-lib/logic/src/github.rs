//! The one HTTP GET of the showcase (`showcase::fetch_github` builds every URL from a checked "owner/repo").
//! 8 s per request, no redirects, at most `cap` bytes read.

use std::io::Read;
use std::time::Duration;

pub fn get(url: &str, accept: &str, cap: usize) -> Result<Vec<u8>, String> {
    let agent: ureq::Agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .max_redirects(0)
        .build()
        .into();
    let resp = agent
        .get(url)
        .header("User-Agent", "pukaar-showcase")
        .header("Accept", accept)
        .call()
        .map_err(|e| e.to_string())?;
    let mut out = Vec::new();
    resp.into_body()
        .into_reader()
        .take(cap as u64)
        .read_to_end(&mut out)
        .map_err(|e| e.to_string())?;
    Ok(out)
}
