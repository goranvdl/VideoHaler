use super::{verify::*, *};
use reqwest::{Url, blocking::Client, redirect::Policy};
use std::time::Duration;

const API: &str = "https://api.github.com/repos/yt-dlp/yt-dlp/releases/latest";
const DOWNLOAD: &str = "https://github.com/yt-dlp/yt-dlp/releases/download";
const NETWORK: &str = "GitHub is niet bereikbaar. Controleer later opnieuw.";
const INVALID: &str = "GitHub gaf geen geldige, stabiele Windows-versie terug.";

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    browser_download_url: String,
}

fn release_version(metadata: &[u8]) -> Result<String, String> {
    let release: Release = serde_json::from_slice(metadata).map_err(|_| INVALID)?;
    let version = release.tag_name;
    if release.draft || release.prerelease || version_key(&version).is_none() {
        return Err(INVALID.into());
    }
    for name in [BINARY, SUMS, SIGNATURE] {
        let mut matches = release.assets.iter().filter(|a| a.name == name);
        let url = &matches.next().ok_or(INVALID)?.browser_download_url;
        if matches.next().is_some() || url != &format!("{DOWNLOAD}/{version}/{name}") {
            return Err(INVALID.into());
        }
    }
    Ok(version)
}

fn redirect_allowed(url: &Url) -> bool {
    // Repository-id van yt-dlp/yt-dlp. De ondertekende CDN-query blijft buiten de logs.
    url.scheme() == "https"
        && url.username().is_empty()
        && url.password().is_none()
        && url.port().is_none()
        && url.host_str() == Some("release-assets.githubusercontent.com")
        && url
            .path()
            .starts_with("/github-production-release-asset/307260205/")
}

pub(super) struct Github(Client);

impl Github {
    pub fn new() -> Result<Self, String> {
        let client = Client::builder()
            .user_agent(concat!(env!("PRODUCT"), "/", env!("CARGO_PKG_VERSION")))
            .https_only(true)
            .referer(false)
            .connect_timeout(Duration::from_secs(8))
            .redirect(Policy::custom(|attempt| {
                if attempt.previous().len() <= 2 && redirect_allowed(attempt.url()) {
                    attempt.follow()
                } else {
                    attempt.stop()
                }
            }))
            .build()
            .map_err(|_| NETWORK)?;
        Ok(Self(client))
    }

    fn fetch(&self, url: &str, max: u64) -> Result<Vec<u8>, String> {
        let seconds = if max == MAX_EXE { 100 } else { 20 };
        let response = self
            .0
            .get(url)
            .timeout(Duration::from_secs(seconds))
            .send()
            .map_err(|_| NETWORK)?;
        if response.status() == 403 || response.status() == 429 {
            return Err("GitHub weigert tijdelijk nieuwe aanvragen. Probeer het later.".into());
        }
        if response.status() != 200 || response.content_length().is_some_and(|len| len > max) {
            return Err(INVALID.into());
        }
        read_limited(response, max).map_err(|_| NETWORK.into())
    }

    pub fn latest(&self) -> Result<String, String> {
        release_version(&self.fetch(API, 1_048_576)?)
    }

    pub fn download(&self, version: &str) -> Result<Package, String> {
        let base = format!("{DOWNLOAD}/{version}");
        let manifest = self.fetch(&format!("{base}/{SUMS}"), MAX_MANIFEST)?;
        let signature = self.fetch(&format!("{base}/{SIGNATURE}"), MAX_SIG)?;
        signed_hash(&manifest, &signature)?;
        let binary = self.fetch(&format!("{base}/{BINARY}"), MAX_EXE)?;
        Ok(Package {
            manifest,
            signature,
            binary,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn only_stable_official_assets() {
        let version = "2026.12.12";
        let assets = [BINARY, SUMS, SIGNATURE].map(|name| {
            serde_json::json!({
                "name": name, "browser_download_url": format!("{DOWNLOAD}/{version}/{name}")
            })
        });
        let mut data = serde_json::json!({
            "tag_name": version, "prerelease": false, "draft": false, "assets": assets,
        });
        let parse = |v: &serde_json::Value| release_version(v.to_string().as_bytes());
        assert_eq!(parse(&data).unwrap(), version);
        data["draft"] = true.into();
        assert!(parse(&data).is_err());
        data["draft"] = false.into();
        data["prerelease"] = true.into();
        assert!(parse(&data).is_err());
        data["prerelease"] = false.into();
        data["assets"][0]["browser_download_url"] = "https://github.com/other/yt-dlp.exe".into();
        assert!(parse(&data).is_err());
    }

    #[test]
    fn redirects_stay_with_repo() {
        let url = "https://release-assets.githubusercontent.com/github-production-release-asset/307260205/id";
        assert!(redirect_allowed(&Url::parse(url).unwrap()));
        for bad in [
            url.replace("https", "http"),
            url.replace("307260205", "1234"),
            url.replace(".com", ".com.evil.invalid"),
            url.replace(".com", ".com:555"),
        ] {
            assert!(!redirect_allowed(&Url::parse(&bad).unwrap()));
        }
    }
}
