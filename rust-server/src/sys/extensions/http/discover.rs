use std::collections::BTreeMap;
use std::io::Read;

pub(super) fn signatures(
    client: &reqwest::blocking::Client,
    base: &reqwest::Url,
) -> Result<BTreeMap<String, crate::Signature>, String> {
    let mut url = base.clone();
    url.path_segments_mut()
        .map_err(|_| "invalid base URL")?
        .push("syscalls_list");
    let bytes = get(client, url)?;
    crate::sys::signature::from_discovery(&bytes)
}

fn get(client: &reqwest::blocking::Client, url: reqwest::Url) -> Result<Vec<u8>, String> {
    let mut response = client
        .get(url)
        .header("Accept", "application/json")
        .send()
        .map_err(|e| e.to_string())?;
    if response.status() != reqwest::StatusCode::OK {
        return Err(format!("syscall discovery status: {}", response.status()));
    }
    read(&mut response)
}

pub(super) fn read(response: &mut impl Read) -> Result<Vec<u8>, String> {
    let mut bytes = Vec::new();
    response
        .read_to_end(&mut bytes)
        .map_err(|e| e.to_string())?;
    Ok(bytes)
}
