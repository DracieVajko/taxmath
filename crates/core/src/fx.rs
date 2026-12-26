//! Kurzy ECB: koľko jednotiek cudzej meny je 1 EUR.

use crate::i18n::pick;
use crate::model::Money;
use chrono::{Datelike, Duration, NaiveDate, Weekday};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap};
use std::io::Read;

/// Cez víkendy a sviatky ECB kurz nevyhlasuje, použije sa posledný vyhlásený.
const MAX_GAP_DAYS: i64 = 7;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FxMethod {
    /// Kurz platný v deň transakcie.
    #[default]
    Daily,
    /// Ročný priemer roka, v ktorom transakcia nastala.
    AnnualAverage,
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum FxError {
    #[error("{} {currency} {} {date}", pick("chýba kurz", "missing exchange rate"), pick("k", "for"))]
    MissingRate { currency: String, date: NaiveDate },
    /// Tabuľka končí skôr, než ECB vyhlásila kurz pre daný deň.
    #[error(
        "{} {currency} {} {date} ({} {last})",
        pick("chýba kurz", "missing exchange rate"),
        pick("k", "for"),
        pick("stiahni novšie kurzy ECB, tieto končia", "download newer ECB rates, these end on")
    )]
    OutdatedRates { currency: String, date: NaiveDate, last: NaiveDate },
    #[error(
        "{} {currency} {} {year}",
        pick("chýbajú kurzy", "missing exchange rates"),
        pick("za rok", "for the year")
    )]
    MissingYear { currency: String, year: i32 },
    #[error("{}: {}", pick("súbor s kurzami sa nedá prečítať", "the exchange rate file cannot be read"), .0)]
    BadFile(String),
}

/// Veľkonočná nedeľa (gregoriánsky kalendár, algoritmus Meeus/Jones/Butcher).
fn easter(year: i32) -> Option<NaiveDate> {
    let (a, b, c) = (year % 19, year / 100, year % 100);
    let (d, e) = (b / 4, b % 4);
    let g = (8 * b + 13) / 25;
    let h = (19 * a + b - d - g + 15) % 30;
    let (i, k) = (c / 4, c % 4);
    let l = (32 + 2 * e + 2 * i - h - k) % 7;
    let m = (a + 11 * h + 19 * l) / 433;
    let month = (h + l - 7 * m + 90) / 25;
    let day = (h + l - 7 * m + 33 * month + 19) % 32;
    NaiveDate::from_ymd_opt(year, month as u32, day as u32)
}

/// Dni, keď ECB vyhlasuje kurzy: pracovné dni systému TARGET (okrem 1. 1., Veľkého piatku,
/// Veľkonočného pondelka, 1. 5., 25. a 26. 12.). Zdroj: ECB, Euro foreign exchange reference rates.
fn is_publication_day(date: NaiveDate) -> bool {
    if matches!(date.weekday(), Weekday::Sat | Weekday::Sun)
        || matches!((date.month(), date.day()), (1, 1) | (5, 1) | (12, 25) | (12, 26))
    {
        return false;
    }
    !easter(date.year())
        .is_some_and(|sunday| date == sunday - Duration::days(2) || date == sunday + Duration::days(1))
}

#[derive(Debug, Clone, Default)]
pub struct FxTable {
    rates: HashMap<String, BTreeMap<NaiveDate, Decimal>>,
}

impl FxTable {
    /// Číta formát ECB `eurofxref-hist.csv` (stĺpec Date a stĺpec pre každú menu).
    pub fn from_ecb_csv(reader: impl Read) -> Result<Self, FxError> {
        let bad = |e: String| FxError::BadFile(e);
        let mut csv = csv::ReaderBuilder::new().flexible(true).from_reader(reader);
        let headers = csv.headers().map_err(|e| bad(e.to_string()))?.clone();
        if headers.get(0).map(|h| h.trim_start_matches('\u{feff}').trim()) != Some("Date") {
            return Err(bad(pick("prvý stĺpec musí byť Date", "the first column must be Date").into()));
        }
        let mut table = Self::default();
        for record in csv.records() {
            let record = record.map_err(|e| bad(e.to_string()))?;
            let raw = record.get(0).unwrap_or_default().trim();
            let date = NaiveDate::parse_from_str(raw, "%Y-%m-%d")
                .map_err(|_| bad(format!("{} {raw:?}", pick("neplatný dátum", "invalid date"))))?;
            for (currency, value) in headers.iter().zip(record.iter()).skip(1) {
                let (currency, value) = (currency.trim(), value.trim());
                if currency.is_empty() || value.is_empty() || value == "N/A" {
                    continue;
                }
                let rate: Decimal = value.parse().map_err(|_| {
                    bad(format!("{} {currency} {value:?} ({date})", pick("neplatný kurz", "invalid rate")))
                })?;
                if rate <= Decimal::ZERO {
                    return Err(bad(format!(
                        "{} {currency} ({date})",
                        pick("kurz musí byť kladný:", "the rate must be positive:")
                    )));
                }
                table.rates.entry(currency.to_owned()).or_default().insert(date, rate);
            }
        }
        Ok(table)
    }

    pub fn is_empty(&self) -> bool {
        self.rates.is_empty()
    }

    pub fn last_date(&self) -> Option<NaiveDate> {
        self.rates.values().filter_map(|m| m.keys().next_back()).max().copied()
    }

    fn daily(&self, currency: &str, date: NaiveDate) -> Result<Decimal, FxError> {
        let missing = || FxError::MissingRate { currency: currency.to_owned(), date };
        let table = self.rates.get(currency).ok_or_else(missing)?;
        let (found, rate) =
            table.range(date - Duration::days(MAX_GAP_DAYS)..=date).next_back().ok_or_else(missing)?;
        // Za koncom tabuľky nesmie starý kurz ticho nahradiť kurz, ktorý ECB medzitým vyhlásila.
        let at_end = table.keys().next_back() == Some(found);
        if at_end && found.iter_days().skip(1).take_while(|day| *day <= date).any(is_publication_day) {
            return Err(FxError::OutdatedRates { currency: currency.to_owned(), date, last: *found });
        }
        Ok(*rate)
    }

    /// Či tabuľka obsahuje kurzy až do posledného dňa roka, keď ich ECB vyhlasuje.
    pub fn year_is_complete(&self, currency: &str, year: i32) -> bool {
        let Some(end) = NaiveDate::from_ymd_opt(year, 12, 31) else { return false };
        let last_needed = (0..14)
            .map(|back| end - Duration::days(back))
            .find(|day| is_publication_day(*day))
            .unwrap_or(end);
        self.rates.get(currency).is_some_and(|m| m.keys().next_back().is_some_and(|d| *d >= last_needed))
    }

    pub fn annual_average(&self, currency: &str, year: i32) -> Result<Decimal, FxError> {
        let missing = || FxError::MissingYear { currency: currency.to_owned(), year };
        let start = NaiveDate::from_ymd_opt(year, 1, 1).ok_or_else(missing)?;
        let end = NaiveDate::from_ymd_opt(year, 12, 31).ok_or_else(missing)?;
        let rates: Vec<Decimal> = self
            .rates
            .get(currency)
            .map(|m| m.range(start..=end).map(|(_, r)| *r).collect())
            .unwrap_or_default();
        if rates.is_empty() {
            return Err(missing());
        }
        let average = rates.iter().sum::<Decimal>() / Decimal::from(rates.len());
        Ok(average.round_dp_with_strategy(4, rust_decimal::RoundingStrategy::MidpointAwayFromZero))
    }

    pub fn to_eur(&self, money: &Money, date: NaiveDate, method: FxMethod) -> Result<Decimal, FxError> {
        if money.currency == "EUR" || money.amount.is_zero() {
            return Ok(money.amount);
        }
        let rate = match method {
            FxMethod::Daily => self.daily(&money.currency, date)?,
            FxMethod::AnnualAverage => self.annual_average(&money.currency, date.year())?,
        };
        Ok(money.amount / rate)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn d(s: &str) -> NaiveDate {
        s.parse().unwrap()
    }

    fn usd(amount: i64) -> Money {
        Money { amount: amount.into(), currency: "USD".into() }
    }

    const CSV: &str = "Date,USD,GBP,\n2025-01-06,1.2500,N/A,\n2025-01-03,1.0000,0.8000,\n";

    #[test]
    fn weekend_uses_last_published_rate() {
        let fx = FxTable::from_ecb_csv(CSV.as_bytes()).unwrap();
        assert_eq!(fx.to_eur(&usd(100), d("2025-01-05"), FxMethod::Daily).unwrap(), 100.into());
        assert_eq!(fx.to_eur(&usd(100), d("2025-01-06"), FxMethod::Daily).unwrap(), 80.into());
    }

    #[test]
    fn stale_or_missing_rate_is_an_error() {
        let fx = FxTable::from_ecb_csv(CSV.as_bytes()).unwrap();
        assert!(fx.to_eur(&usd(1), d("2025-02-01"), FxMethod::Daily).is_err());
        assert!(fx.to_eur(&usd(1), d("2025-01-02"), FxMethod::Daily).is_err());
    }

    #[test]
    fn old_table_never_supplies_a_rate_for_a_later_working_day() {
        // 3. 1. 2025 bol piatok, 6. 1. pondelok; tabuľka končí piatkom.
        let fx = FxTable::from_ecb_csv("Date,USD\n2025-01-03,1.0000\n".as_bytes()).unwrap();
        assert!(fx.to_eur(&usd(1), d("2025-01-05"), FxMethod::Daily).is_ok());
        assert!(matches!(
            fx.to_eur(&usd(1), d("2025-01-06"), FxMethod::Daily),
            Err(FxError::OutdatedRates { .. })
        ));
    }

    #[test]
    fn target_holidays_keep_the_last_rate() {
        // Veľký piatok 3. 4. 2026 a Veľkonočný pondelok 6. 4. 2026 nemajú vlastný kurz.
        let fx = FxTable::from_ecb_csv("Date,USD\n2026-04-02,1.1000\n".as_bytes()).unwrap();
        assert!(fx.to_eur(&usd(1), d("2026-04-06"), FxMethod::Daily).is_ok());
        assert!(fx.to_eur(&usd(1), d("2026-04-07"), FxMethod::Daily).is_err());
        assert_eq!(easter(2025), Some(d("2025-04-20")));
    }

    #[test]
    fn unfinished_year_is_recognised() {
        let table = |last: &str| FxTable::from_ecb_csv(format!("Date,USD\n{last},1.1\n").as_bytes()).unwrap();
        assert!(!table("2026-12-23").year_is_complete("USD", 2026));
        assert!(table("2026-12-31").year_is_complete("USD", 2026));
        // 31. 12. 2023 bola nedeľa, posledný kurz roka je z 29. 12.
        assert!(table("2023-12-29").year_is_complete("USD", 2023));
    }

    #[test]
    fn annual_average_is_mean_of_daily_rates() {
        let fx = FxTable::from_ecb_csv(CSV.as_bytes()).unwrap();
        assert_eq!(fx.annual_average("USD", 2025).unwrap(), "1.1250".parse().unwrap());
        assert!(fx.annual_average("USD", 2024).is_err());
    }

    #[test]
    fn rejects_foreign_or_broken_files() {
        assert!(FxTable::from_ecb_csv("Action,Time\nBuy,1\n".as_bytes()).is_err());
        assert!(FxTable::from_ecb_csv("Date,USD\n2025-01-03,0\n".as_bytes()).is_err());
    }
}
