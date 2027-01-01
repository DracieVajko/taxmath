//! Scenáre so slovenskými pravidlami. Očakávané hodnoty sú vypočítané ručne.

use taxmath_core::Decimal;
use taxmath_core::fx::FxTable;
use taxmath_core::lots::CostMethod;
use taxmath_core::model::{Asset, Event, EventKind, Money, SCHEMA_VERSION, Skipped, Statement};
use taxmath_core::project::{Override, Overrides};
use taxmath_core::rules::Rules;
use taxmath_core::sk::{DividendProfitYear, EtfDistribution, Report, Settings, Severity, calculate};

const RATES: &str = "Date,USD\n2025-12-31,1.2500\n2025-07-01,1.2500\n2025-01-02,1.2500\n";

fn dec(s: &str) -> Decimal {
    s.parse().unwrap()
}

fn eur(amount: &str) -> Money {
    Money { amount: dec(amount), currency: "EUR".into() }
}

fn event(id: &str, date: &str, isin: &str, kind: EventKind) -> Event {
    Event {
        id: id.into(),
        time: format!("{date}T12:00:00").parse().unwrap(),
        symbol: isin.into(),
        isin: isin.into(),
        name: isin.into(),
        country: String::new(),
        fees: vec![],
        kind,
    }
}

fn buy(id: &str, date: &str, asset: Asset, quantity: &str, amount: &str) -> Event {
    event(id, date, "US0000000001", EventKind::Buy { asset, quantity: dec(quantity), amount: eur(amount) })
}

fn sell(id: &str, date: &str, asset: Asset, quantity: &str, amount: &str) -> Event {
    event(id, date, "US0000000001", EventKind::Sell { asset, quantity: dec(quantity), amount: eur(amount) })
}

fn derivative(id: &str, result: &str) -> Event {
    event(id, "2025-05-05", "", EventKind::DerivativeResult { result: eur(result) })
}

fn dividend(id: &str, isin: &str, asset: Asset, gross: &str, tax: &str) -> Event {
    let kind =
        EventKind::Dividend { asset, amount: eur(gross), net_of_tax: false, tax_withheld: Some(eur(tax)) };
    event(id, "2025-06-06", isin, kind)
}

fn statement(events: Vec<Event>) -> Statement {
    Statement {
        schema: SCHEMA_VERSION,
        broker: "Test".into(),
        source_file: "test.csv".into(),
        events,
        skipped: vec![],
        warnings: vec![],
    }
}

fn settings() -> Settings {
    Settings { year: 2025, ..Settings::default() }
}

fn run_with(statements: &[Statement], overrides: &Overrides, settings: &Settings) -> Report {
    let fx = FxTable::from_ecb_csv(RATES.as_bytes()).unwrap();
    calculate(statements, overrides, settings, &fx, &Rules::for_year(settings.year).unwrap())
}

fn run(events: Vec<Event>) -> Report {
    run_with(&[statement(events)], &Overrides::new(), &settings())
}

#[test]
fn financial_administration_example_900_gain_taxes_400() {
    // FS SR 575795: predaj 3 100, nákup 2 200, oslobodenie 500, zdaní sa 400.
    let report = run(vec![
        buy("1", "2025-01-10", Asset::Stock, "1", "2200"),
        sell("2", "2025-08-10", Asset::Stock, "1", "3100"),
    ]);
    assert_eq!(report.securities.base, dec("400"));
    assert_eq!(report.tax_other_income, dec("76"));
    assert_eq!(report.health_estimate, dec("60")); // 400 * 15 %
}

#[test]
fn financial_administration_derivative_example_nets_losses() {
    // FS SR 150797: zisky 1 000, straty 400, základ 600.
    let report = run(vec![derivative("1", "1000"), derivative("2", "-400")]);
    assert_eq!(report.derivatives.base, dec("600"));
    assert_eq!(report.derivatives.exemption, dec("0")); // limit 500 EUR sa nevzťahuje
}

#[test]
fn gain_up_to_500_is_exempt_and_not_reported() {
    let report = run(vec![
        buy("1", "2025-01-10", Asset::Stock, "1", "1000"),
        sell("2", "2025-08-10", Asset::Stock, "1", "1500"),
    ]);
    assert_eq!(report.securities.base, dec("0"));
    assert!(report.lines.is_empty());
    assert!(!report.must_file);
}

#[test]
fn loss_in_one_category_does_not_reduce_another() {
    let report = run(vec![
        buy("1", "2025-01-10", Asset::Stock, "1", "5000"),
        sell("2", "2025-08-10", Asset::Stock, "1", "1000"),
        derivative("3", "1000"),
    ]);
    assert_eq!(report.other_income_base, dec("1000"));
    let r71 = report.lines.iter().find(|l| l.place == "r. 71").unwrap();
    assert_eq!(r71.value, dec("1000"));
}

#[test]
fn over_one_year_is_exempt_and_its_loss_is_ignored() {
    let report = run(vec![
        buy("1", "2023-01-10", Asset::Etf, "1", "10000"),
        sell("2", "2025-02-10", Asset::Etf, "1", "5000"),
        event(
            "3",
            "2025-01-10",
            "US0000000009",
            EventKind::Buy { asset: Asset::Stock, quantity: dec("1"), amount: eur("10000") },
        ),
        event(
            "4",
            "2025-03-10",
            "US0000000009",
            EventKind::Sell { asset: Asset::Stock, quantity: dec("1"), amount: eur("15000") },
        ),
    ]);
    // FS SR: 15000 - 10000 - 500 = 4500, strata z oslobodených papierov sa nezapočíta.
    assert_eq!(report.securities.base, dec("4500"));
    assert_eq!(report.exempt_disposals.len(), 1);
}

#[test]
fn unregulated_paper_loses_the_one_year_exemption() {
    let events = vec![
        buy("1", "2023-01-10", Asset::Stock, "1", "1000"),
        sell("2", "2025-02-10", Asset::Stock, "1", "3000"),
    ];
    let overrides = Overrides::from([(
        "US0000000001".to_owned(),
        Override { regulated_market: Some(false), ..Override::default() },
    )]);
    let report = run_with(&[statement(events)], &overrides, &settings());
    assert_eq!(report.securities.base, dec("1500"));
}

#[test]
fn crypto_has_no_time_test_and_no_500_exemption() {
    let report = run(vec![
        buy("1", "2020-01-10", Asset::Crypto, "1", "1000"),
        sell("2", "2025-02-10", Asset::Crypto, "1", "1300"),
    ]);
    assert_eq!(report.crypto.base, dec("300"));
}

#[test]
fn foreign_tax_credit_is_capped_per_country() {
    let report = run(vec![
        dividend("1", "US0000000001", Asset::Stock, "100", "15"),
        dividend("2", "GB0000000002", Asset::Stock, "100", "0"),
    ]);
    // USA: 7 - min(15, 7) = 0. Británia: 7. Prebytok z USA britskú daň neznižuje.
    assert_eq!(report.tax_dividends, dec("7"));
    assert_eq!(report.health_estimate, dec("0"));
}

#[test]
fn treaty_cap_depends_on_country() {
    // Írsko 10 %: zo zrazených 15 % sa započíta 10, nie 15. SK daň 7 % = 7, teda strop je SK daň.
    // Pri 19 % z § 7 (ETF výplata, čl. 10) je rozdiel vidieť: 19 - min(15, 10) = 9.
    let report = run(vec![dividend("1", "IE0000000002", Asset::Etf, "100", "15")]);
    assert_eq!(report.capital[0].credit, dec("10"));
    assert_eq!(report.tax_capital, dec("9"));
    assert!(report.issues.iter().any(|i| i.text.contains("IE")));
}

#[test]
fn interest_treaty_cap_of_zero_gives_no_credit() {
    // Dlhopis z Nemecka: úroky sa podľa zmluvy zdaňujú len v SR, zrazená daň sa nezapočíta.
    let report = run(vec![dividend("1", "DE0000000003", Asset::Bond, "100", "10")]);
    assert_eq!(report.capital[0].credit, dec("0"));
    assert_eq!(report.tax_capital, dec("19"));
}

#[test]
fn unverified_treaty_falls_back_to_paid_and_slovak_tax() {
    // Japonsko nie je v tabuľke: zápočet = min(20, 19), žiadna odhadnutá sadzba, upozornenie.
    let report = run(vec![dividend("1", "JP0000000004", Asset::Etf, "100", "20")]);
    assert_eq!(report.capital[0].treaty_cap, None);
    assert_eq!(report.capital[0].credit, dec("19"));
    assert!(report.issues.iter().any(|i| i.text.contains("JP") && i.text.contains("§ 45")));
}

#[test]
fn dividends_from_2024_profit_use_ten_percent() {
    let events = vec![dividend("1", "GB0000000002", Asset::Stock, "100", "0")];
    let settings = Settings { dividend_profit_year: DividendProfitYear::Profit2024, ..settings() };
    let report = run_with(&[statement(events)], &Overrides::new(), &settings);
    assert_eq!(report.tax_dividends, dec("10"));
}

#[test]
fn etf_distribution_follows_the_selected_interpretation() {
    let events = || vec![dividend("1", "IE0000000002", Asset::Etf, "100", "0")];
    let cautious = run(events());
    assert_eq!((cautious.tax_capital, cautious.health_estimate), (dec("19"), dec("15")));

    let settings = Settings { etf_distribution: EtfDistribution::ProfitShare, ..settings() };
    let share = run_with(&[statement(events())], &Overrides::new(), &settings);
    assert_eq!((share.tax_dividends, share.health_estimate), (dec("7"), dec("0")));
}

#[test]
fn salary_pushes_gain_into_higher_band() {
    let settings = Settings { other_tax_base: dec("48000"), ..settings() };
    let report = run_with(&[statement(vec![derivative("1", "1000")])], &Overrides::new(), &settings);
    // 441,43 * 19 % + 558,57 * 25 % = 223,51
    assert_eq!(report.tax_other_income, dec("223.51"));
}

#[test]
fn missing_purchase_makes_result_incomplete() {
    let report = run(vec![sell("2", "2025-08-10", Asset::Stock, "1", "3100")]);
    assert!(!report.is_complete());
    assert_eq!(report.issues[0].severity, Severity::Error);
}

#[test]
fn missing_rate_makes_result_incomplete() {
    let mut result = derivative("1", "0");
    result.kind =
        EventKind::DerivativeResult { result: Money { amount: dec("100"), currency: "JPY".into() } };
    assert!(!run(vec![result]).is_complete());
}

#[test]
fn important_skipped_rows_make_result_incomplete() {
    let mut s = statement(vec![]);
    s.skipped.push(Skipped { row: 7, reason: "delenie akcií".into(), important: true });
    assert!(!run_with(&[s], &Overrides::new(), &settings()).is_complete());
}

#[test]
fn overlapping_statements_count_each_event_once() {
    let s = statement(vec![derivative("1", "1000")]);
    let report = run_with(&[s.clone(), s], &Overrides::new(), &settings());
    assert_eq!(report.derivatives.income, dec("1000"));
    assert!(report.is_complete());
}

#[test]
fn positive_swap_is_income_and_cost_is_expense() {
    let mut position = derivative("1", "100");
    position.fees = vec![eur("-5")];
    let mut other = derivative("2", "-50");
    other.fees = vec![eur("3")];
    let report = run(vec![position, other]);
    assert_eq!((report.derivatives.income, report.derivatives.expense), (dec("105"), dec("53")));
}

#[test]
fn cost_methods_differ() {
    let events = || {
        vec![
            buy("1", "2025-01-10", Asset::Stock, "1", "1000"),
            buy("2", "2025-02-10", Asset::Stock, "1", "2000"),
            sell("3", "2025-08-10", Asset::Stock, "1", "3000"),
        ]
    };
    let average = Settings { cost_method: CostMethod::WeightedAverage, ..settings() };
    assert_eq!(run(events()).securities.base, dec("1500"));
    let report = run_with(&[statement(events())], &Overrides::new(), &average);
    assert_eq!(report.securities.base, dec("1000"));
}

#[test]
fn order_of_statements_does_not_change_the_result() {
    let a = statement(vec![buy("1", "2025-01-10", Asset::Stock, "2", "2000")]);
    let b = statement(vec![sell("2", "2025-08-10", Asset::Stock, "2", "4000")]);
    let first = run_with(&[a.clone(), b.clone()], &Overrides::new(), &settings());
    let second = run_with(&[b, a], &Overrides::new(), &settings());
    assert_eq!(first.tax_total, second.tax_total);
    assert_eq!(first.securities.base, dec("1500"));
}

#[test]
fn filing_threshold_counts_income_not_profit() {
    // Zisk 1 EUR, ale príjem 2 900 EUR je nad hranicou 2 876,90.
    let report = run(vec![
        buy("1", "2025-01-10", Asset::Crypto, "1", "2899"),
        sell("2", "2025-02-10", Asset::Crypto, "1", "2900"),
    ]);
    assert!(report.must_file);
}

fn usd(amount: &str) -> Money {
    Money { amount: dec(amount), currency: "USD".into() }
}

#[test]
fn purchase_uses_purchase_day_rate_and_sale_uses_sale_day_rate() {
    let fx = FxTable::from_ecb_csv("Date,USD\n2025-08-11,1.0000\n2025-01-10,1.2500\n".as_bytes()).unwrap();
    let trade = |id: &str, date: &str, kind| event(id, date, "US0000000001", kind);
    let mut purchase = trade(
        "1",
        "2025-01-10",
        EventKind::Buy { asset: Asset::Stock, quantity: dec("1"), amount: usd("1250") },
    );
    purchase.fees = vec![usd("12.5")];
    let sale = trade(
        "2",
        "2025-08-11",
        EventKind::Sell { asset: Asset::Stock, quantity: dec("1"), amount: usd("2000") },
    );
    let report = calculate(
        &[statement(vec![purchase, sale])],
        &Overrides::new(),
        &settings(),
        &fx,
        &Rules::for_year(2025).unwrap(),
    );
    // Nákup 1250 / 1,25 + poplatok 12,5 / 1,25 = 1010 €, predaj 2000 / 1,00 = 2000 €.
    assert_eq!((report.securities.expense, report.securities.income), (dec("1010"), dec("2000")));
    assert_eq!(report.securities.base, dec("490"));
}

#[test]
fn same_account_from_two_formats_is_an_error() {
    let csv = statement(vec![buy("EOF1", "2025-01-10", Asset::Stock, "3", "300")]);
    let mut pdf = statement(vec![buy("a1b2-1", "2025-01-10", Asset::Stock, "3.0", "300")]);
    pdf.source_file = "vypis.pdf".into();
    pdf.events[0].time += chrono::Duration::hours(1); // PDF v miestnom čase, CSV v UTC
    let report = run_with(&[csv, pdf], &Overrides::new(), &settings());
    assert!(!report.is_complete());
    assert!(report.issues[0].text.contains("vypis.pdf"));
}

#[test]
fn repeated_operation_number_with_other_data_is_not_dropped() {
    let report = run(vec![derivative("7", "100"), derivative("7", "250")]);
    assert_eq!(report.derivatives.income, dec("350"));
    assert!(report.issues.iter().any(|i| i.severity == Severity::Review && i.text.contains('7')));
}

#[test]
fn impossible_numbers_are_reported_and_do_not_crash() {
    let huge = "79228162514264337593543950335";
    let report = run(vec![
        buy("1", "2025-01-10", Asset::Stock, huge, huge),
        sell("2", "2025-02-10", Asset::Stock, "-5", "10"),
        event("3", "2025-01-11", "US0000000001", EventKind::Split { ratio: dec("0") }),
    ]);
    assert_eq!(report.issues.iter().filter(|i| i.severity == Severity::Error).count(), 3);
    assert_eq!(report.tax_total, dec("0"));
}

#[test]
fn international_isin_prefix_is_not_a_country() {
    let report = run(vec![dividend("1", "XS0000000001", Asset::Stock, "100", "0")]);
    assert_eq!(report.dividends[0].country, "??");
}

#[test]
fn listing_condition_and_unfinished_average_are_mentioned() {
    let mut events = vec![
        buy("1", "2023-01-10", Asset::Stock, "1", "1000"),
        sell("2", "2025-02-10", Asset::Stock, "1", "3000"),
    ];
    let withheld = EventKind::Dividend {
        asset: Asset::Stock,
        amount: usd("100"),
        net_of_tax: false,
        tax_withheld: Some(usd("15")),
    };
    events.push(event("3", "2025-07-01", "US0000000001", withheld));
    let complete = run(events.clone());
    assert!(complete.issues.iter().any(|i| i.severity == Severity::Info && i.text.contains("IPO")));
    assert!(!complete.issues.iter().any(|i| i.text.contains("ročný priemer")));

    let fx = FxTable::from_ecb_csv("Date,USD\n2025-07-01,1.2500\n".as_bytes()).unwrap();
    let rules = Rules::for_year(2025).unwrap();
    let partial = calculate(&[statement(events)], &Overrides::new(), &settings(), &fx, &rules);
    assert!(partial.issues.iter().any(|i| i.text.contains("ročný priemer")));
}
