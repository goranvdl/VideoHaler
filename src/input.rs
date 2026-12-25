//! Valideer met url, maar geef de oorspronkelijke link ongewijzigd aan yt-dlp.
use crate::i18n::tr;
use std::collections::HashSet;
use url::Url;

pub fn invalid() -> &'static str {
    tr(
        "Enter one full HTTP or HTTPS link per line, without spaces or login details.",
        "Vul één volledige http- of https-link per regel in, zonder spaties of inloggegevens.",
    )
}

pub fn duplicate() -> &'static str {
    tr(
        "This video is already in the queue.",
        "Deze video staat al in de wachtrij.",
    )
}

pub fn parse(input: &str) -> Result<&str, &'static str> {
    let s = input.trim();
    if s.len() > 8192
        || s.chars()
            .any(|c| c.is_control() || c.is_whitespace() || c == '\\')
    {
        return Err(invalid());
    }
    let (scheme, rest) = s.split_once("://").ok_or_else(invalid)?;
    let host = rest.split(['/', '?', '#']).next().ok_or_else(invalid)?;
    if !matches!(scheme.to_ascii_lowercase().as_str(), "https" | "http")
        || host.is_empty()
        || host.contains('@')
    {
        return Err(invalid());
    }
    let url = Url::parse(s).map_err(|_| invalid())?;
    if url.host_str().is_none() || !url.username().is_empty() || url.password().is_some() {
        return Err(invalid());
    }
    Ok(s)
}
#[derive(Default, Debug)]
pub struct Batch {
    pub links: Vec<String>,
    pub duplicates: usize,
    pub invalid: usize,
    pub highlight: Option<u64>,
}
pub fn batch(text: &str, mut find: impl FnMut(&str) -> Option<u64>) -> Batch {
    let mut b = Batch::default();
    let mut seen = HashSet::new();
    for row in text.lines().filter(|x| !x.trim().is_empty()) {
        match parse(row) {
            Ok(link) => {
                if let Some(id) = find(link) {
                    b.highlight = Some(id);
                    b.duplicates += 1
                } else if !seen.insert(link) {
                    b.duplicates += 1
                } else {
                    b.links.push(link.to_string())
                }
            }
            Err(_) => b.invalid += 1,
        }
    }
    b
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn safe() {
        for bad in [
            "file:///a",
            "C:\\a",
            "http:foo",
            "http:///a",
            "ftp://server",
            "https://@a",
            "https://user:pass@a/",
            "https://foo/a\nbad",
            "text https://x",
            "https://host/#a b",
            "https://[",
            "https://a\\b",
            &format!("https://example.test/{}", "a".repeat(8192)),
        ] {
            assert!(parse(bad).is_err(), "{bad}")
        }
        let exact = "https://EXAMPLE.test/%ab?x=1&sig=a%2bb#f";
        assert_eq!(parse(&format!(" {exact} ")), Ok(exact));
        let b = batch("https://a\nbad\nhttps://a\nhttps://b\nhttps://c", |x| {
            (x == "https://b").then_some(42)
        });
        assert_eq!(
            (b.links.len(), b.invalid, b.duplicates, b.highlight),
            (2, 1, 2, Some(42))
        )
    }
}
