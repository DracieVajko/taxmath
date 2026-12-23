//! Slovenské pravidlá pre fyzickú osobu – nepodnikateľa s rezidenciou v SR.
//!
//! Iné rezidencie sa doplnia neskôr ako samostatné moduly vedľa tohto.

use crate::fx::{FxError, FxMethod, FxTable};
use crate::lots::{CostMethod, Disposal, Inventory};
use crate::model::{Asset, Event, EventKind, Money, Statement};
use crate::project::Overrides;
use crate::rules::Rules;
use crate::{cents, euro};
use chrono::{Datelike, NaiveDate};
use rust_decimal::Decimal;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashMap, HashSet};

/// Strop zápočtu z hrubej dividendy. Zmluvy SR ho pri portfóliových investoroch bežne
/// určujú na 15 % alebo menej; vyššiu zrážku treba žiadať späť v štáte zdroja.
const TREATY_CAP: Decimal = Decimal::from_parts(15, 0, 0, false, 2);

/// Predpony ISIN, pri ktorých treba ručne overiť zmluvu a nespolupracujúci štát.
const REVIEW_COUNTRIES: [&str; 11] = ["BM", "CW", "GG", "HK", "IM", "JE", "KY", "LR", "MH", "PA", "VG"];

const UNKNOWN_COUNTRY: &str = "??";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DividendProfitYear {
    /// Zisk za rok 2025 a neskôr alebo 2017 až 2023.
    #[default]
    Standard,
    /// Zisk vykázaný za rok 2024.
    Profit2024,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EtfDistribution {
    /// § 7: 19 % a zdravotné poistenie (opatrnejší výklad).
    #[default]
    CapitalIncome,
    /// § 51e: ako podiel na zisku, bez zdravotného poistenia.
    ProfitShare,
}

/// Stav daňovníka. Zatiaľ je informatívny: ovplyvňuje vysvetlenie odvodov,
/// nie samotný výpočet dane.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TaxpayerStatus {
    #[default]
    Employee,
    Student,
    SelfEmployed,
    SelfPayer,
    Pensioner,
    Unemployed,
    Other,
}

impl TaxpayerStatus {
    pub const ALL: [TaxpayerStatus; 7] = [
        TaxpayerStatus::Employee,
        TaxpayerStatus::Student,
        TaxpayerStatus::SelfEmployed,
        TaxpayerStatus::SelfPayer,
        TaxpayerStatus::Pensioner,
        TaxpayerStatus::Unemployed,
        TaxpayerStatus::Other,
    ];

    pub fn label(self) -> &'static str {
        match self {
            TaxpayerStatus::Employee => "Zamestnanec",
            TaxpayerStatus::Student => "Študent",
            TaxpayerStatus::SelfEmployed => "SZČO",
            TaxpayerStatus::SelfPayer => "Samoplatiteľ",
            TaxpayerStatus::Pensioner => "Dôchodca",
            TaxpayerStatus::Unemployed => "Nezamestnaný",
            TaxpayerStatus::Other => "Iný stav",
        }
    }
}

/// Zdravotná poisťovňa je iba evidenčný údaj pre ročné zúčtovanie.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum HealthInsurer {
    Vszp,
    Dovera,
    Union,
    #[default]
    Unknown,
}

impl HealthInsurer {
    pub const ALL: [HealthInsurer; 4] =
        [HealthInsurer::Vszp, HealthInsurer::Dovera, HealthInsurer::Union, HealthInsurer::Unknown];

    pub fn label(self) -> &'static str {
        match self {
            HealthInsurer::Vszp => "VšZP",
            HealthInsurer::Dovera => "Dôvera",
            HealthInsurer::Union => "Union",
            HealthInsurer::Unknown => "Neviem",
        }
    }
}

/// Pripojenie asistenta na OpenAI-kompatibilný endpoint (OpenAI, Unsloth, lokálny server).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AgentSettings {
    pub base_url: String,
    pub model: String,
    /// Dokumenty, ktoré asistent smie použiť ako podklad.
    pub docs: Vec<std::path::PathBuf>,
}

impl Default for AgentSettings {
    fn default() -> Self {
        Self { base_url: "https://api.openai.com/v1".into(), model: "gpt-4o-mini".into(), docs: Vec::new() }
    }
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub year: i32,
    /// Dvojpísmenový kód daňovej rezidencie. Počíta sa zatiaľ iba pre SK.
    pub residency: String,
    /// Kód jazyka rozhrania, predvolene angličtina.
    pub language: String,
    /// Úroveň logovania: error, warn, info, debug alebo trace.
    pub log_level: String,
    pub status: TaxpayerStatus,
    pub health_insurer: HealthInsurer,
    /// Svetlý alebo tmavý vzhľad okna.
    pub dark_mode: bool,
    pub agent: AgentSettings,
    pub fx_method: FxMethod,
    pub cost_method: CostMethod,
    pub dividend_profit_year: DividendProfitYear,
    pub etf_distribution: EtfDistribution,
    /// Základ dane z iných príjmov (napr. zamestnanie) po nezdaniteľnej časti.
    pub other_tax_base: Decimal,
    /// Hrubé zdaniteľné príjmy mimo investícií, pre povinnosť podať priznanie.
    pub other_gross_income: Decimal,
    pub health_insured_in_sk: bool,
    /// Osoba so zdravotným postihnutím má polovičnú sadzbu poistenia.
    pub health_half_rate: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            year: 2026,
            residency: "SK".into(),
            language: "en".into(),
            log_level: "info".into(),
            status: TaxpayerStatus::default(),
            health_insurer: HealthInsurer::default(),
            dark_mode: false,
            agent: AgentSettings::default(),
            fx_method: FxMethod::default(),
            cost_method: CostMethod::default(),
            dividend_profit_year: DividendProfitYear::default(),
            etf_distribution: EtfDistribution::default(),
            other_tax_base: Decimal::ZERO,
            other_gross_income: Decimal::ZERO,
            health_insured_in_sk: true,
            health_half_rate: false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Severity {
    /// Výsledok je neúplný alebo nesprávny, kým sa to nevyrieši.
    Error,
    /// Treba skontrolovať alebo rozhodnúť.
    Review,
    Info,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Issue {
    pub severity: Severity,
    pub text: String,
}

/// Príjmy a výdavky jedného druhu príjmu. Strata sa nikam neprenáša.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct Category {
    pub income: Decimal,
    pub expense: Decimal,
    pub exemption: Decimal,
    pub base: Decimal,
}

impl Category {
    fn close(&mut self, exemption_limit: Decimal) {
        self.income = cents(self.income);
        self.expense = cents(self.expense);
        let gain = (self.income - self.expense).max(Decimal::ZERO);
        self.exemption = gain.min(exemption_limit);
        self.base = gain - self.exemption;
    }

    pub fn result(&self) -> Decimal {
        self.income - self.expense
    }
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
pub struct ForeignIncome {
    pub country: String,
    pub gross: Decimal,
    pub foreign_tax: Decimal,
    pub sk_tax: Decimal,
    pub credit: Decimal,
    pub due: Decimal,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct IncomeRow {
    pub date: NaiveDate,
    pub broker: String,
    pub instrument: String,
    pub name: String,
    pub country: String,
    /// `§ 51e` alebo `§ 7`.
    pub regime: &'static str,
    pub gross: Decimal,
    pub foreign_tax: Decimal,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct DerivativeRow {
    pub date: NaiveDate,
    pub broker: String,
    pub name: String,
    pub income: Decimal,
    pub expense: Decimal,
}

#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct FormLine {
    pub place: &'static str,
    pub label: &'static str,
    pub value: Decimal,
}

#[derive(Debug, Clone, Serialize)]
pub struct Report {
    pub residency: &'static str,
    pub year: i32,
    pub form: String,
    pub lines_verified: bool,
    pub deadline: NaiveDate,
    pub deadline_extended: NaiveDate,
    pub deadline_foreign: NaiveDate,
    pub variable_symbol: String,

    pub securities: Category,
    pub securities_exempt: Category,
    pub derivatives: Category,
    pub crypto: Category,
    pub capital_base: Decimal,
    pub capital: Vec<ForeignIncome>,
    pub dividend_rate: Decimal,
    pub dividends: Vec<ForeignIncome>,

    pub other_income_base: Decimal,
    pub tax_other_income: Decimal,
    pub tax_capital: Decimal,
    pub tax_dividends: Decimal,
    pub tax_total: Decimal,
    pub health_rate: Decimal,
    pub health_estimate: Decimal,

    pub gross_taxable_income: Decimal,
    pub filing_threshold: Decimal,
    pub must_file: bool,

    pub lines: Vec<FormLine>,
    pub taxable_disposals: Vec<Disposal>,
    pub exempt_disposals: Vec<Disposal>,
    pub crypto_disposals: Vec<Disposal>,
    pub derivative_rows: Vec<DerivativeRow>,
    pub income_rows: Vec<IncomeRow>,
    pub issues: Vec<Issue>,
}

impl Report {
    pub fn is_complete(&self) -> bool {
        self.issues.iter().all(|i| i.severity != Severity::Error)
    }
}

struct Calculator<'a> {
    settings: &'a Settings,
    overrides: &'a Overrides,
    fx: &'a FxTable,
    inventories: HashMap<(String, String), Inventory>,
    disposals: Vec<Disposal>,
    derivatives: Vec<DerivativeRow>,
    income: Vec<IncomeRow>,
    issues: Vec<Issue>,
    seen_issues: HashSet<String>,
}

pub fn calculate(
    statements: &[Statement],
    overrides: &Overrides,
    settings: &Settings,
    fx: &FxTable,
    rules: &Rules,
) -> Report {
    let mut calculator = Calculator {
        settings,
        overrides,
        fx,
        inventories: HashMap::new(),
        disposals: Vec::new(),
        derivatives: Vec::new(),
        income: Vec::new(),
        issues: Vec::new(),
        seen_issues: HashSet::new(),
    };
    calculator.collect_import_notes(statements);
    for (broker, event) in calculator.ordered_events(statements) {
        calculator.process(broker, event);
    }
    calculator.finish(rules)
}

impl<'a> Calculator<'a> {
    /// Text v jazyku projektu; slovenský originál ostáva kľúčom v GUI katalógu.
    fn say(&self, sk: &str, en: &str) -> String {
        if self.settings.language.eq_ignore_ascii_case("sk") { sk.to_owned() } else { en.to_owned() }
    }

    fn issue(&mut self, severity: Severity, text: String) {
        if self.seen_issues.insert(text.clone()) {
            self.issues.push(Issue { severity, text });
        }
    }

    fn collect_import_notes(&mut self, statements: &[Statement]) {
        for statement in statements {
            for warning in &statement.warnings {
                self.issue(Severity::Review, format!("{}: {warning}", statement.source_file));
            }
            for skipped in &statement.skipped {
                if skipped.important {
                    let text =
                        format!("{}, riadok {}: {}", statement.source_file, skipped.row, skipped.reason);
                    self.issue(Severity::Error, text);
                }
            }
        }
    }

    /// Zoradí udalosti podľa času a vyhodí duplicity z prekrývajúcich sa výpisov.
    fn ordered_events<'s>(&mut self, statements: &'s [Statement]) -> Vec<(&'s str, &'s Event)> {
        let mut seen = HashSet::new();
        let mut events = Vec::new();
        let mut duplicates = 0;
        for statement in statements {
            for event in &statement.events {
                if event.time.year() > self.settings.year {
                    continue;
                }
                if seen.insert((statement.broker.as_str(), event.id.as_str())) {
                    events.push((statement.broker.as_str(), event));
                } else {
                    duplicates += 1;
                }
            }
        }
        if duplicates > 0 {
            let text = self.say(
                &format!("Vynechané duplicitné záznamy z prekrývajúcich sa výpisov: {duplicates}"),
                &format!("Skipped duplicate records from overlapping statements: {duplicates}"),
            );
            self.issue(Severity::Info, text);
        }
        events.sort_by_key(|(_, e)| (e.time, matches!(e.kind, EventKind::Sell { .. })));
        events
    }

    fn eur(&mut self, money: &Money, date: NaiveDate) -> Decimal {
        let result = self.fx.to_eur(money, date, self.settings.fx_method);
        self.or_report(result)
    }

    /// Daň zaplatená v zahraničí sa vždy prepočíta ročným priemerom (§ 31 ods. 4).
    fn foreign_tax_eur(&mut self, money: &Money, year: i32) -> Decimal {
        if money.currency == "EUR" || money.amount.is_zero() {
            return money.amount;
        }
        let result = self.fx.annual_average(&money.currency, year).map(|rate| money.amount / rate);
        self.or_report(result)
    }

    fn or_report(&mut self, result: Result<Decimal, FxError>) -> Decimal {
        result.unwrap_or_else(|error| {
            self.issue(Severity::Error, format!("{error}; suma je počítaná ako 0"));
            Decimal::ZERO
        })
    }

    fn fees_eur(&mut self, event: &Event) -> Decimal {
        event.fees.iter().map(|fee| self.eur(fee, event.time.date())).sum()
    }

    fn asset_of(&self, event: &Event, imported: Asset) -> Asset {
        self.overrides.get(event.instrument()).and_then(|o| o.asset).unwrap_or(imported)
    }

    /// Štát zdroja: ručná oprava, údaj z výpisu, predpona ISIN. Pri ADR je v ISIN štát
    /// depozitára, nie emitenta.
    fn country_of(&self, event: &Event) -> String {
        let manual = self.overrides.get(event.instrument()).and_then(|o| o.country.as_deref());
        [manual, Some(event.country.as_str()), event.isin.get(..2)]
            .into_iter()
            .flatten()
            .find(|code| code.len() == 2 && code.bytes().all(|b| b.is_ascii_uppercase()))
            .unwrap_or(UNKNOWN_COUNTRY)
            .to_owned()
    }

    fn process(&mut self, broker: &str, event: &Event) {
        let date = event.time.date();
        let in_year = date.year() == self.settings.year;
        let key = (broker.to_owned(), event.instrument().to_owned());
        match &event.kind {
            EventKind::Buy { quantity, amount, .. } => {
                let cost = self.eur(amount, date) + self.fees_eur(event);
                self.inventories.entry(key).or_default().buy(date, *quantity, cost);
            }
            EventKind::Split { ratio } => {
                self.inventories.entry(key).or_default().split(*ratio);
            }
            EventKind::Sell { asset, quantity, amount } => {
                let method = self.settings.cost_method;
                let matches = self.inventories.entry(key).or_default().sell(*quantity, method);
                if !in_year || quantity.is_zero() {
                    return;
                }
                let proceeds = self.eur(amount, date);
                let fees = self.fees_eur(event);
                for part in matches {
                    let share = part.quantity / *quantity;
                    if part.acquired.is_none() {
                        let text = self.say(
                            &format!(
                                "{} {}: pri predaji {date} chýba nákup {} ks. Doplň starší výpis, \
                                 zatiaľ je nákupná cena 0",
                                event.instrument(),
                                event.name,
                                part.quantity.normalize()
                            ),
                            &format!(
                                "{} {}: no purchase found for the sale on {date} of {} units. \
                                 Add an older statement; the cost is 0 for now",
                                event.instrument(),
                                event.name,
                                part.quantity.normalize()
                            ),
                        );
                        self.issue(Severity::Error, text);
                    }
                    self.disposals.push(Disposal {
                        broker: broker.to_owned(),
                        instrument: event.instrument().to_owned(),
                        name: event.name.clone(),
                        asset: self.asset_of(event, *asset),
                        acquired: part.acquired,
                        sold: date,
                        quantity: part.quantity,
                        proceeds: proceeds * share,
                        cost: part.cost,
                        sale_fees: fees * share,
                    });
                }
            }
            EventKind::ClosedPosition { asset, quantity, opened, cost, proceeds } if in_year => {
                let disposal = Disposal {
                    broker: broker.to_owned(),
                    instrument: event.instrument().to_owned(),
                    name: event.name.clone(),
                    asset: self.asset_of(event, *asset),
                    acquired: Some(opened.date()),
                    sold: date,
                    quantity: *quantity,
                    proceeds: self.eur(proceeds, date),
                    cost: self.eur(cost, opened.date()),
                    sale_fees: self.fees_eur(event),
                };
                self.disposals.push(disposal);
            }
            EventKind::DerivativeResult { result } if in_year => {
                let result = self.eur(result, date);
                let fees = self.fees_eur(event);
                // Kladný swap je príjem, nie záporný výdavok.
                let (mut income, mut expense) = (Decimal::ZERO, Decimal::ZERO);
                for flow in [result, -fees] {
                    if flow > Decimal::ZERO { income += flow } else { expense -= flow }
                }
                self.derivatives.push(DerivativeRow {
                    date,
                    broker: broker.to_owned(),
                    name: if event.name.is_empty() { event.symbol.clone() } else { event.name.clone() },
                    income,
                    expense,
                });
            }
            EventKind::Dividend { asset, amount, net_of_tax, tax_withheld } if in_year => {
                let asset = self.asset_of(event, *asset);
                if asset == Asset::Derivative {
                    let text = self.say(
                        &format!("{}: dividendová úprava CFD {date} je zaradená k derivátom", event.symbol),
                        &format!(
                            "{}: CFD dividend adjustment on {date} is treated as a derivative",
                            event.symbol
                        ),
                    );
                    self.issue(Severity::Info, text);
                    let value = self.eur(amount, date);
                    self.derivatives.push(DerivativeRow {
                        date,
                        broker: broker.to_owned(),
                        name: format!("{} dividendová úprava", event.symbol),
                        income: value.max(Decimal::ZERO),
                        expense: (-value).max(Decimal::ZERO),
                    });
                    return;
                }
                let fund = matches!(asset, Asset::Etf | Asset::Etc);
                let profit_share = !fund && asset != Asset::Bond
                    || fund && self.settings.etf_distribution == EtfDistribution::ProfitShare;
                let regime = if profit_share { "§ 51e" } else { "§ 7" };
                let mut gross = self.eur(amount, date);
                if let (true, Some(tax)) = (net_of_tax, tax_withheld) {
                    gross += self.eur(tax, date);
                }
                self.push_income(broker, event, regime, gross, tax_withheld.as_ref());
            }
            EventKind::Interest { amount, tax_withheld } if in_year => {
                let gross = self.eur(amount, date);
                self.push_income(broker, event, "§ 7", gross, tax_withheld.as_ref());
            }
            _ => {}
        }
    }

    fn push_income(
        &mut self,
        broker: &str,
        event: &Event,
        regime: &'static str,
        gross: Decimal,
        tax: Option<&Money>,
    ) {
        let date = event.time.date();
        let country = self.country_of(event);
        if REVIEW_COUNTRIES.contains(&country.as_str()) {
            let text = self.say(
                &format!(
                    "{} {}: over, či má štát {country} zmluvu so SR a či nie je nespolupracujúci (sadzba 35 %)",
                    event.instrument(),
                    event.name
                ),
                &format!(
                    "{} {}: check whether {country} has a treaty with Slovakia and is not a non-cooperative state (35 % rate)",
                    event.instrument(),
                    event.name
                ),
            );
            self.issue(Severity::Review, text);
        }
        let foreign_tax = tax.map_or(Decimal::ZERO, |tax| self.foreign_tax_eur(tax, date.year()));
        self.income.push(IncomeRow {
            date,
            broker: broker.to_owned(),
            instrument: event.instrument().to_owned(),
            name: event.name.clone(),
            country,
            regime,
            gross,
            foreign_tax,
        });
    }

    /// Zápočet po štátoch: najviac zaplatená daň, zmluvný strop a slovenská daň.
    fn by_country(&self, regime: &str, rate: Decimal) -> Vec<ForeignIncome> {
        let mut countries: BTreeMap<&str, ForeignIncome> = BTreeMap::new();
        for row in self.income.iter().filter(|row| row.regime == regime) {
            let entry = countries.entry(&row.country).or_default();
            entry.gross += row.gross;
            entry.foreign_tax += row.foreign_tax;
        }
        countries
            .into_iter()
            .map(|(country, sums)| {
                // Opravy a vrátenia môžu dať záporný súčet, z neho sa daň nepočíta.
                let gross = cents(sums.gross).max(Decimal::ZERO);
                let foreign_tax = cents(sums.foreign_tax).max(Decimal::ZERO);
                let sk_tax = cents(gross * rate);
                let credit = foreign_tax.min(cents(gross * TREATY_CAP)).min(sk_tax);
                ForeignIncome {
                    country: country.to_owned(),
                    gross,
                    foreign_tax,
                    sk_tax,
                    credit,
                    due: sk_tax - credit,
                }
            })
            .collect()
    }

    fn is_exempt(&self, disposal: &Disposal) -> bool {
        let regulated =
            self.overrides.get(&disposal.instrument).and_then(|o| o.regulated_market).unwrap_or(true);
        regulated && disposal.held_over_one_year()
    }

    fn finish(mut self, rules: &Rules) -> Report {
        let settings = self.settings;
        let zero = Decimal::ZERO;
        let mut securities = Category::default();
        let mut securities_exempt = Category::default();
        let mut derivatives = Category::default();
        let mut crypto = Category::default();
        let (mut taxable, mut exempt, mut crypto_disposals) = (Vec::new(), Vec::new(), Vec::new());

        for disposal in std::mem::take(&mut self.disposals) {
            let (category, rows) = match disposal.asset {
                Asset::Derivative => {
                    self.derivatives.push(DerivativeRow {
                        date: disposal.sold,
                        broker: disposal.broker.clone(),
                        name: disposal.name.clone(),
                        income: disposal.proceeds,
                        expense: disposal.expense(),
                    });
                    continue;
                }
                Asset::Crypto => (&mut crypto, &mut crypto_disposals),
                _ if self.is_exempt(&disposal) => (&mut securities_exempt, &mut exempt),
                _ => (&mut securities, &mut taxable),
            };
            category.income += disposal.proceeds;
            category.expense += disposal.expense();
            rows.push(disposal);
        }
        for row in &self.derivatives {
            derivatives.income += row.income;
            derivatives.expense += row.expense;
        }

        securities.close(rules.limits.securities_exemption);
        securities_exempt.close(zero);
        securities_exempt.base = zero;
        derivatives.close(zero);
        crypto.close(zero);

        let dividend_rate = match settings.dividend_profit_year {
            DividendProfitYear::Standard => rules.rates.dividend,
            DividendProfitYear::Profit2024 => rules.rates.dividend_profit_2024,
        };
        let dividends = self.by_country("§ 51e", dividend_rate);
        let capital = self.by_country("§ 7", rules.rates.capital_income);
        let sum = |rows: &[ForeignIncome], f: fn(&ForeignIncome) -> Decimal| -> Decimal {
            rows.iter().map(f).sum()
        };

        let other_income_base = securities.base + derivatives.base + crypto.base;
        let tax_other_income = cents(
            rules.income_tax(settings.other_tax_base + other_income_base)
                - rules.income_tax(settings.other_tax_base),
        );
        let capital_base = sum(&capital, |c| c.gross);
        let tax_capital = sum(&capital, |c| c.due);
        let tax_dividends = sum(&dividends, |c| c.due);

        let health_rate = match (settings.health_insured_in_sk, settings.health_half_rate) {
            (false, _) => zero,
            (true, false) => rules.rates.health,
            (true, true) => rules.rates.health / Decimal::TWO,
        };
        let health_estimate = cents((other_income_base + capital_base) * health_rate);

        // Do hranice sa rátajú zdaniteľné príjmy, nie zisky.
        let securities_income =
            if securities.base > zero { securities.income - securities.exemption } else { zero };
        let gross_taxable_income = settings.other_gross_income
            + securities_income
            + derivatives.income
            + crypto.income
            + capital_base
            + sum(&dividends, |c| c.gross);

        self.explain_choices(settings, rules, &dividends, &capital);
        if securities.result() < zero {
            let text = self.say(
                "Zdaniteľné obchody s cennými papiermi skončili v strate. Strata sa nedá započítať \
                 s derivátmi ani kryptom a neprenáša sa do ďalšieho roka",
                "Taxable securities trades ended in a loss. The loss cannot offset derivatives or \
                 crypto and does not carry forward.",
            );
            self.issue(Severity::Info, text);
        }
        if securities_exempt.result() < zero {
            let text = self.say(
                "Papiere držané nad rok skončili v strate. Oslobodené obchody sa so ziskovými nezapočítavajú",
                "Securities held over a year ended in a loss. Exempt trades are not netted against profitable ones.",
            );
            self.issue(Severity::Info, text);
        }

        let lines = form_lines(
            (&securities, securities_income),
            &derivatives,
            &crypto,
            &capital,
            &dividends,
            dividend_rate,
        );
        self.derivatives.sort_by_key(|row| row.date);
        for row in &mut self.derivatives {
            row.income = cents(row.income);
            row.expense = cents(row.expense);
        }
        for row in &mut self.income {
            row.gross = cents(row.gross);
            row.foreign_tax = cents(row.foreign_tax);
        }
        // Detaily predajov ostávajú nezaokrúhlené, aby súčet riadkov sedel so súhrnom
        // koša; zobrazuje sa až v okne a v Exceli na centy.
        self.issues.sort_by_key(|issue| issue.severity);

        Report {
            residency: "SK",
            year: rules.year,
            form: rules.filing.form.clone(),
            lines_verified: rules.filing.lines_verified,
            deadline: rules.filing.deadline,
            deadline_extended: rules.filing.deadline_extended,
            deadline_foreign: rules.filing.deadline_foreign,
            variable_symbol: rules.filing.variable_symbol.clone(),
            securities,
            securities_exempt,
            derivatives,
            crypto,
            capital_base,
            capital,
            dividend_rate,
            dividends,
            other_income_base,
            tax_other_income,
            tax_capital,
            tax_dividends,
            tax_total: tax_other_income + tax_capital + tax_dividends,
            health_rate,
            health_estimate,
            must_file: gross_taxable_income > rules.limits.filing_threshold,
            gross_taxable_income,
            filing_threshold: rules.limits.filing_threshold,
            lines,
            taxable_disposals: taxable,
            exempt_disposals: exempt,
            crypto_disposals,
            derivative_rows: self.derivatives,
            income_rows: self.income,
            issues: self.issues,
        }
    }

    fn explain_choices(
        &mut self,
        settings: &Settings,
        rules: &Rules,
        dividends: &[ForeignIncome],
        capital: &[ForeignIncome],
    ) {
        let low: Decimal = dividends
            .iter()
            .map(|d| (cents(d.gross * rules.rates.dividend) - d.foreign_tax).max(Decimal::ZERO))
            .sum();
        let high: Decimal = dividends
            .iter()
            .map(|d| (cents(d.gross * rules.rates.dividend_profit_2024) - d.foreign_tax).max(Decimal::ZERO))
            .sum();
        if low != high {
            let text = self.say(
                &format!(
                    "Doplatok z dividend závisí od roku zisku: {} pri 7 %, {} pri 10 % \
                     (zisk za rok 2024). Vyber v Nastaveniach",
                    euro(low),
                    euro(high)
                ),
                &format!(
                    "Tax due on dividends depends on the profit year: {} at 7 %, {} at 10 % \
                     (2024 profit). Choose in Settings",
                    euro(low),
                    euro(high)
                ),
            );
            self.issue(Severity::Review, text);
        }
        if self.income.iter().any(|row| row.regime == "§ 7" && row.instrument.len() == 12)
            && settings.etf_distribution == EtfDistribution::CapitalIncome
        {
            let text = self.say(
                "Výplaty z ETF sú zaradené do § 7 (19 % a zdravotné poistenie). Výklad nie je \
                 jednotný, over ho pre svoj fond alebo zmeň v Nastaveniach",
                "ETF distributions are treated as § 7 income (19 % and health insurance). The \
                 interpretation is not uniform; check it for your fund or change it in Settings",
            );
            self.issue(Severity::Review, text);
        }
        if dividends.iter().any(|c| c.country == UNKNOWN_COUNTRY)
            || capital.iter().any(|c| c.country == UNKNOWN_COUNTRY && c.foreign_tax > Decimal::ZERO)
        {
            let text = self.say(
                "Pri niektorých výplatách chýba ISIN, preto nie je známy štát zdroja (??). Doplň ho do oddielu XIII",
                "Some payments have no ISIN, so the source country is unknown (??). Fill it in section XIII",
            );
            self.issue(Severity::Review, text);
        }
        let excess: Vec<&str> = dividends
            .iter()
            .filter(|d| d.foreign_tax > cents(d.gross * TREATY_CAP) + Decimal::ONE)
            .map(|d| d.country.as_str())
            .collect();
        if !excess.is_empty() {
            let text = self.say(
                &format!(
                    "V štátoch {} bola zrazená daň nad 15 %. Nad zmluvnú sadzbu sa nezapočíta, \
                     rozdiel sa žiada späť v štáte zdroja (pri USA skontroluj W-8BEN)",
                    excess.join(", ")
                ),
                &format!(
                    "Tax above 15 % was withheld in {}. The excess over the treaty rate is not \
                     credited; claim it back in the source country (for the US check W-8BEN)",
                    excess.join(", ")
                ),
            );
            self.issue(Severity::Review, text);
        }
        if !rules.filing.lines_verified {
            let text = self.say(
                &format!(
                    "Čísla riadkov sú z tlačiva za rok 2025. Pred podaním ich porovnaj s tlačivom {}",
                    rules.filing.form
                ),
                &format!(
                    "Line numbers come from the 2025 form. Compare them with form {} before filing",
                    rules.filing.form
                ),
            );
            self.issue(Severity::Review, text);
        }
        if settings.other_tax_base.is_zero() {
            let text = self.say(
                "Základ dane z iných príjmov je 0. Ak máš mzdu, doplň ho v Nastaveniach, inak môže \
                 byť sadzba podhodnotená",
                "The tax base from other income is 0. If you have a salary, enter it in Settings; \
                 otherwise the rate may be underestimated",
            );
            self.issue(Severity::Review, text);
        }
    }
}

/// Riadky podľa tlačiva DPFOBv25.
fn form_lines(
    (securities, securities_income): (&Category, Decimal),
    derivatives: &Category,
    crypto: &Category,
    capital: &[ForeignIncome],
    dividends: &[ForeignIncome],
    dividend_rate: Decimal,
) -> Vec<FormLine> {
    let zero = Decimal::ZERO;
    let mut lines = Vec::new();
    let mut add = |place, label, value: Decimal| lines.push(FormLine { place, label, value });

    let (mut income8, mut expense8) = (zero, zero);
    let rows = [
        ("Tab. 3, r. 5, stĺ. 1", "Tab. 3, r. 5, stĺ. 2", "Cenné papiere", securities_income, securities),
        ("Tab. 3, r. 10, stĺ. 1", "Tab. 3, r. 10, stĺ. 2", "Deriváty", derivatives.income, derivatives),
        ("Tab. 3, r. 16, stĺ. 1", "Tab. 3, r. 16, stĺ. 2", "Kryptoaktíva", crypto.income, crypto),
    ];
    for (income_place, expense_place, label, income, category) in rows {
        if income > zero {
            // Výdavky nad príjem sa pri každom druhu príjmu neprihliadajú.
            let expense = category.expense.min(income);
            add(income_place, label, income);
            add(expense_place, label, expense);
            income8 += income;
            expense8 += expense;
        }
    }
    if income8 > zero {
        add("Tab. 3, r. 19, stĺ. 1", "Príjmy § 8 spolu", income8);
        add("Tab. 3, r. 19, stĺ. 2", "Výdavky § 8 spolu", expense8);
        add("r. 71", "Čiastkový základ dane § 8", income8 - expense8);
    }

    let sum = |rows: &[ForeignIncome], f: fn(&ForeignIncome) -> Decimal| rows.iter().map(f).sum::<Decimal>();
    if !capital.is_empty() {
        add("r. 66", "Príjmy § 7 (tab. 2, r. 11)", sum(capital, |c| c.gross));
        add("r. 68", "Osobitný základ dane § 7", sum(capital, |c| c.gross));
        add("r. 106", "Daň 19 % z r. 68", sum(capital, |c| c.sk_tax));
        add("r. 110", "Úhrn zahraničných príjmov § 7", sum(capital, |c| c.gross));
        add("r. 111", "Daň zaplatená v zahraničí", sum(capital, |c| c.foreign_tax));
        add("r. 114", "Daň uznaná na zápočet", sum(capital, |c| c.credit));
        add("r. 115", "Daň § 7 po zápočte", sum(capital, |c| c.due));
    }
    if !dividends.is_empty() {
        add("Príl. 2, r. 06", "Podiely na zisku spolu", sum(dividends, |c| c.gross));
        add("Príl. 2, r. 07", "Osobitný základ dane § 51e", sum(dividends, |c| c.gross));
        add("Príl. 2, r. 08", "Sadzba dane v %", (dividend_rate * Decimal::ONE_HUNDRED).normalize());
        add("Príl. 2, r. 09", "Daň", sum(dividends, |c| c.sk_tax));
        add("Príl. 2, r. 13", "Úhrn podielov na zápočet", sum(dividends, |c| c.gross));
        add("Príl. 2, r. 14", "Daň zaplatená v zahraničí", sum(dividends, |c| c.foreign_tax));
        add("Príl. 2, r. 17", "Daň uznaná na zápočet", sum(dividends, |c| c.credit));
        add("Príl. 2, r. 18", "Daň po zápočte", sum(dividends, |c| c.due));
        add("Príl. 2, r. 28", "Daň § 51e spolu", sum(dividends, |c| c.due));
    }
    lines
}
