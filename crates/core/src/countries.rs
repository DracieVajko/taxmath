//! Research summary pravidiel podľa krajiny. Ide o AI research podklady, nie o právne overené pravidlá.
//! Výpočet je plne implementovaný iba pre Slovensko; ostatné krajiny sú výskumný prehľad.

use serde::Deserialize;
use std::sync::OnceLock;

#[derive(Debug, Clone, Deserialize)]
pub struct CountryInfo {
    pub code: String,
    pub name: String,
    pub tax_year: Option<i32>,
    pub confidence: String,
    pub rates: String,
    pub income_tax: String,
    pub health: String,
    pub social: String,
    pub time_test: String,
    pub allowance: String,
    pub allowance_note: String,
    pub loss_note: String,
    pub notes: String,
    #[serde(default)]
    pub unverified: Vec<String>,
}

pub fn all() -> &'static [CountryInfo] {
    static ALL: OnceLock<Vec<CountryInfo>> = OnceLock::new();
    ALL.get_or_init(|| serde_json::from_str(include_str!("../rules/countries.json")).unwrap_or_default())
}

pub fn get(code: &str) -> Option<&'static CountryInfo> {
    all().iter().find(|country| country.code.eq_ignore_ascii_case(code))
}

pub fn label(code: &str) -> String {
    get(code).map(|country| format!("{} ({})", country.name, country.code)).unwrap_or_else(|| code.to_owned())
}
