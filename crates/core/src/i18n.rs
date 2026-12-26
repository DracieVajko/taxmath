//! Jazyk správ jadra. Zdrojový jazyk je slovenčina, druhý je angličtina.

use std::sync::atomic::{AtomicBool, Ordering};

static ENGLISH: AtomicBool = AtomicBool::new(false);

pub fn set_english(english: bool) {
    ENGLISH.store(english, Ordering::Relaxed);
}

pub fn is_english() -> bool {
    ENGLISH.load(Ordering::Relaxed)
}

/// Kód jazyka pre Python skripty.
pub fn code() -> &'static str {
    pick("sk", "en")
}

pub fn pick<T>(sk: T, en: T) -> T {
    if is_english() { en } else { sk }
}

/// Slovenčine rozumie aj používateľ s českým systémom.
pub fn system_prefers_slovak() -> bool {
    sys_locale::get_locale().is_some_and(|tag| {
        let tag = tag.to_ascii_lowercase();
        tag.starts_with("sk") || tag.starts_with("cs")
    })
}
