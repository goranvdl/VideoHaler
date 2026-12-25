//! One application instance shares a language between the UI and worker threads.
//! External messages (including media titles) are always kept verbatim.
use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    #[serde(rename = "nl")]
    Dutch,
    #[default]
    #[serde(rename = "en", other)]
    English,
}

static DUTCH: AtomicBool = AtomicBool::new(false);

pub fn set_language(value: Language) {
    DUTCH.store(value == Language::Dutch, Ordering::Relaxed);
}

pub fn language() -> Language {
    if DUTCH.load(Ordering::Relaxed) {
        Language::Dutch
    } else {
        Language::English
    }
}

pub fn tr(english: &'static str, dutch: &'static str) -> &'static str {
    match language() {
        Language::English => english,
        Language::Dutch => dutch,
    }
}
