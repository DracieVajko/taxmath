//! Ročné parametre pravidiel. Nový rok = nový TOML súbor, nie zmena kódu.

use crate::i18n::pick;
use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Band {
    /// Horná hranica pásma vrátane; posledné pásmo ju nemá.
    pub up_to: Option<Decimal>,
    pub rate: Decimal,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rates {
    pub capital_income: Decimal,
    pub dividend: Decimal,
    pub dividend_profit_2024: Decimal,
    pub dividend_noncooperative: Decimal,
    pub health: Decimal,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Limits {
    pub securities_exemption: Decimal,
    pub filing_threshold: Decimal,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Filing {
    pub deadline: NaiveDate,
    pub deadline_extended: NaiveDate,
    pub deadline_foreign: NaiveDate,
    pub form: String,
    pub variable_symbol: String,
    pub lines_verified: bool,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Rules {
    pub country: String,
    pub year: i32,
    pub income_tax_bands: Vec<Band>,
    pub rates: Rates,
    pub limits: Limits,
    pub filing: Filing,
}

#[derive(Debug, thiserror::Error)]
pub enum RulesError {
    #[error("{} {} ({} 2025, 2026)",
        pick("zatiaľ nie sú pravidlá pre rok", "there are no rules yet for the year"),
        .0,
        pick("podporované:", "supported:"))]
    UnsupportedYear(i32),
    #[error("{}: {}", pick("chybný súbor pravidiel", "invalid rules file"), .0)]
    Invalid(#[from] toml::de::Error),
}

pub const SUPPORTED_YEARS: [i32; 2] = [2025, 2026];

impl Rules {
    pub fn for_year(year: i32) -> Result<Self, RulesError> {
        let source = match year {
            2025 => include_str!("../rules/sk-2025.toml"),
            2026 => include_str!("../rules/sk-2026.toml"),
            _ => return Err(RulesError::UnsupportedYear(year)),
        };
        Ok(toml::from_str(source)?)
    }

    /// Progresívna daň zo základu dane.
    pub fn income_tax(&self, base: Decimal) -> Decimal {
        let mut tax = Decimal::ZERO;
        let mut lower = Decimal::ZERO;
        for band in &self.income_tax_bands {
            let upper = band.up_to.map_or(base, |limit| limit.min(base));
            if upper > lower {
                tax += (upper - lower) * band.rate;
            }
            lower = band.up_to.unwrap_or(lower);
        }
        tax
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cents;

    #[test]
    fn progressive_tax_matches_financial_administration_example() {
        // FS SR: 19 % zo základu 48 441,43 = 9 203,87
        let rules = Rules::for_year(2025).unwrap();
        assert_eq!(cents(rules.income_tax("48441.43".parse().unwrap())), "9203.87".parse().unwrap());
        assert_eq!(cents(rules.income_tax("48541.43".parse().unwrap())), "9228.87".parse().unwrap());
    }

    #[test]
    fn four_bands_from_2026() {
        let rules = Rules::for_year(2026).unwrap();
        // 43983,32*0,19 + 16365,89*0,25 + 14661,11*0,30 + 4989,68*0,35
        assert_eq!(cents(rules.income_tax("80000".parse().unwrap())), "18593.02".parse().unwrap());
    }

    #[test]
    fn all_supported_years_load() {
        for year in SUPPORTED_YEARS {
            assert_eq!(Rules::for_year(year).unwrap().year, year);
        }
        assert!(Rules::for_year(2024).is_err());
    }
}
