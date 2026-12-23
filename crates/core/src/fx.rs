//! Kurzy ECB: koľko jednotiek cudzej meny je 1 EUR.

use crate::model::Money;
use chrono::{Datelike, Duration, NaiveDate};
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
    #[error("chýba kurz {currency} k {date}")]
    MissingRate { currency: String, date: NaiveDate },
    #[error("chýbajú kurzy {currency} za rok {year}")]
    MissingYear { currency: String, year: i32 },
    #[error("súbor s kurzami sa nedá prečítať: {0}")]
    BadFile(String),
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
            return Err(bad("prvý stĺpec musí byť Date".into()));
        }
        let mut table = Self::default();
        for record in csv.records() {
            let record = record.map_err(|e| bad(e.to_string()))?;
            let raw = record.get(0).unwrap_or_default().trim();
            let date = NaiveDate::parse_from_str(raw, "%Y-%m-%d")
                .map_err(|_| bad(format!("neplatný dátum {raw:?}")))?;
            for (currency, value) in headers.iter().zip(record.iter()).skip(1) {
                let (currency, value) = (currency.trim(), value.trim());
                if currency.is_empty() || value.is_empty() || value == "N/A" {
                    continue;
                }
                let rate: Decimal =
                    value.parse().map_err(|_| bad(format!("neplatný kurz {currency} {value:?} k {date}")))?;
                if rate <= Decimal::ZERO {
                    return Err(bad(format!("kurz {currency} k {date} musí byť kladný")));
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
        self.rates
            .get(currency)
            .and_then(|m| m.range(date - Duration::days(MAX_GAP_DAYS)..=date).next_back())
            .map(|(_, rate)| *rate)
            .ok_or_else(|| FxError::MissingRate { currency: currency.to_owned(), date })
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
        Ok(average.round_dp(4))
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
