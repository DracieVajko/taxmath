//! Výpočtové jadro: normalizované udalosti -> daňové podklady.
//!
//! Zatiaľ podporuje iba daňového rezidenta SR. Vstupný model (`model`), kurzy (`fx`)
//! a párovanie nákupov (`lots`) od krajiny nezávisia; slovenské pravidlá sú v `sk`.

pub mod countries;
pub mod diag;
pub mod fx;
pub mod i18n;
pub mod importer;
pub mod integration;
pub mod lots;
pub mod model;
pub mod net;
pub mod prefs;
pub mod project;
pub mod rules;
pub mod sk;
pub mod update;

pub use rust_decimal::Decimal;

/// Zaokrúhlenie na centy (matematicky, 5 smerom od nuly).
pub fn cents(value: Decimal) -> Decimal {
    value.round_dp_with_strategy(2, rust_decimal::RoundingStrategy::MidpointAwayFromZero)
}

/// 1234.5 -> `1 234,50 €`
pub fn euro(value: Decimal) -> String {
    let plain = format!("{:.2}", value.abs());
    let (whole, fraction) = plain.split_once('.').unwrap_or((&plain, "00"));
    let mut grouped = String::new();
    for (position, digit) in whole.chars().enumerate() {
        if position > 0 && (whole.len() - position).is_multiple_of(3) {
            grouped.push('\u{a0}');
        }
        grouped.push(digit);
    }
    let sign = if value < Decimal::ZERO { "-" } else { "" };
    format!("{sign}{grouped},{fraction}\u{a0}€")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_amounts_in_slovak() {
        assert_eq!(euro("1234567.5".parse().unwrap()), "1\u{a0}234\u{a0}567,50\u{a0}€");
        assert_eq!(euro("-12".parse().unwrap()), "-12,00\u{a0}€");
    }
}
