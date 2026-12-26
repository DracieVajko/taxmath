//! Normalizovaný model. Python importéry prekladajú výpisy brokerov do tohto tvaru.

use chrono::NaiveDateTime;
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};

/// Verzia kontraktu medzi Python importérom a jadrom.
pub const SCHEMA_VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Money {
    pub amount: Decimal,
    pub currency: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Asset {
    Stock,
    Etf,
    /// Burzový dlhový papier na komoditu alebo krypto (ETC, ETN).
    Etc,
    Bond,
    Crypto,
    Derivative,
}

impl Asset {
    pub const ALL: [Asset; 6] =
        [Asset::Stock, Asset::Etf, Asset::Etc, Asset::Bond, Asset::Crypto, Asset::Derivative];

    pub fn label(self) -> &'static str {
        match self {
            Asset::Stock => "Akcia",
            Asset::Etf => "ETF",
            Asset::Etc => "ETC / ETN",
            Asset::Bond => "Dlhopis",
            Asset::Crypto => "Kryptoaktívum",
            Asset::Derivative => "CFD / derivát",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum EventKind {
    /// `amount` je cena bez poplatkov.
    Buy {
        asset: Asset,
        quantity: Decimal,
        amount: Money,
    },
    Sell {
        asset: Asset,
        quantity: Decimal,
        amount: Money,
    },
    /// Broker už spároval nákup s predajom (eToro, XTB).
    ClosedPosition {
        asset: Asset,
        quantity: Decimal,
        opened: NaiveDateTime,
        cost: Money,
        proceeds: Money,
    },
    /// Uzavretý derivát, `result` je zisk alebo strata pred poplatkami.
    DerivativeResult {
        result: Money,
    },
    Dividend {
        asset: Asset,
        amount: Money,
        /// `true`, ak je `amount` už po zrážke zahraničnej dane.
        #[serde(default)]
        net_of_tax: bool,
        #[serde(default)]
        tax_withheld: Option<Money>,
    },
    Interest {
        amount: Money,
        #[serde(default)]
        tax_withheld: Option<Money>,
    },
    /// Delenie akcií: počet kusov sa vynásobí `ratio`.
    Split {
        ratio: Decimal,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Event {
    pub id: String,
    pub time: NaiveDateTime,
    #[serde(default)]
    pub symbol: String,
    #[serde(default)]
    pub isin: String,
    #[serde(default)]
    pub name: String,
    /// Štát zdroja výplaty, ak ho importér pozná; inak sa odvodí z ISIN.
    #[serde(default)]
    pub country: String,
    #[serde(default)]
    pub fees: Vec<Money>,
    #[serde(flatten)]
    pub kind: EventKind,
}

impl Event {
    /// Kľúč nástroja: ISIN, ak existuje, inak symbol.
    pub fn instrument(&self) -> &str {
        if self.isin.is_empty() { &self.symbol } else { &self.isin }
    }

    /// Štát podľa predpony ISIN. `XS` a `EU` sú medzinárodné kódy, nie štáty.
    pub fn isin_country(&self) -> Option<&str> {
        self.isin
            .get(..2)
            .filter(|code| code.bytes().all(|b| b.is_ascii_uppercase()) && !matches!(*code, "XS" | "EU"))
    }

    pub fn asset(&self) -> Option<Asset> {
        match &self.kind {
            EventKind::Buy { asset, .. }
            | EventKind::Sell { asset, .. }
            | EventKind::ClosedPosition { asset, .. }
            | EventKind::Dividend { asset, .. } => Some(*asset),
            EventKind::DerivativeResult { .. } => Some(Asset::Derivative),
            _ => None,
        }
    }
}

/// Riadok výpisu, ktorý importér vedome nespracoval.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Skipped {
    pub row: u32,
    pub reason: String,
    /// `true` = môže ovplyvniť daň, používateľ to musí vyriešiť.
    pub important: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Statement {
    pub schema: u32,
    pub broker: String,
    pub source_file: String,
    pub events: Vec<Event>,
    #[serde(default)]
    pub skipped: Vec<Skipped>,
    #[serde(default)]
    pub warnings: Vec<String>,
}
