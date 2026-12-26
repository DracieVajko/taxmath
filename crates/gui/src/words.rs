//! Texty okna. Každý text stojí v kóde naraz po slovensky aj po anglicky,
//! takže prekladač Rustu nepustí text, ktorému chýba jeden z jazykov.

use chrono::{Datelike, NaiveDate};
pub use taxmath_core::i18n::pick as tr;

/// Text s hodnotami: `trf!("Rok {year}", "Year {year}")`.
macro_rules! trf {
    ($sk:literal, $en:literal $(, $($arg:tt)*)?) => {
        if taxmath_core::i18n::is_english() {
            format!($en $(, $($arg)*)?)
        } else {
            format!($sk $(, $($arg)*)?)
        }
    };
}
pub(crate) use trf;

/// Počet so správnym tvarom slova: 1 záznam, 2 záznamy, 5 záznamov.
pub fn count(number: usize, slovak: [&str; 3], english: [&str; 2]) -> String {
    let word = if taxmath_core::i18n::is_english() {
        english[usize::from(number != 1)]
    } else {
        match number {
            1 => slovak[0],
            2..=4 => slovak[1],
            _ => slovak[2],
        }
    };
    format!("{number}\u{a0}{word}")
}

pub fn day(date: NaiveDate) -> String {
    if taxmath_core::i18n::is_english() {
        date.format("%-d %b %Y").to_string()
    } else {
        format!("{}.\u{a0}{}.\u{a0}{}", date.day(), date.month(), date.year())
    }
}

pub fn yes_no(value: bool) -> &'static str {
    if value { tr("áno", "yes") } else { tr("nie", "no") }
}
