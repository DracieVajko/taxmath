//! Príkazový riadok: rovnaký výpočet ako v okne, vhodný na testy a automatizáciu.

use anyhow::{Context, Result, bail};
use clap::Parser;
use std::path::PathBuf;
use taxmath_core::fx::FxTable;
use taxmath_core::project::Project;
use taxmath_core::rules::Rules;
use taxmath_core::sk::{DividendProfitYear, Severity, calculate};
use taxmath_core::{Decimal, importer};

/// Daňové podklady z investícií pre rezidenta SR.
#[derive(Parser)]
#[command(name = "taxmath-cli", version)]
struct Args {
    /// Výpisy brokerov (.csv, .xlsx, .pdf).
    statements: Vec<PathBuf>,
    /// Projekt uložený z okna; ostatné prepínače ho prepíšu.
    #[arg(long)]
    project: Option<PathBuf>,
    #[arg(long)]
    year: Option<i32>,
    /// Kurzy ECB (eurofxref-hist.csv).
    #[arg(long)]
    rates: Option<PathBuf>,
    /// Základ dane z iných príjmov po nezdaniteľnej časti.
    #[arg(long)]
    other_base: Option<Decimal>,
    /// Dividendy zo zisku za rok 2024 (10 %).
    #[arg(long)]
    dividends_2024: bool,
    /// Uložiť podklady do .xlsx.
    #[arg(long)]
    xlsx: Option<PathBuf>,
    /// Vypísať celý výsledok ako JSON.
    #[arg(long)]
    json: bool,
    /// Úroveň logovania: error, warn, info, debug alebo trace.
    #[arg(long, default_value = "info")]
    log_level: String,
}

fn main() -> Result<()> {
    let args = Args::parse();
    taxmath_core::diag::init(taxmath_core::diag::Level::parse(&args.log_level), None, true);
    taxmath_core::diag::install_panic_hook();
    if let Some(path) = taxmath_core::diag::path() {
        eprintln!("log: {}", path.display());
    }
    let mut project = match &args.project {
        Some(path) => Project::load(path)?,
        None => Project::default(),
    };
    if let Some(year) = args.year {
        project.settings.year = year;
    }
    if let Some(base) = args.other_base {
        project.settings.other_tax_base = base;
    }
    if args.dividends_2024 {
        project.settings.dividend_profit_year = DividendProfitYear::Profit2024;
    }
    for path in &args.statements {
        let statement =
            importer::import_statement(path).with_context(|| format!("výpis {}", path.display()))?;
        project.statements.push(statement);
    }
    if project.statements.is_empty() {
        bail!("zadaj aspoň jeden výpis alebo --project");
    }
    let fx = match args.rates.or(project.rates_file.take()) {
        Some(path) => {
            let file = std::fs::File::open(&path).with_context(|| format!("kurzy {}", path.display()))?;
            FxTable::from_ecb_csv(file)?
        }
        None => FxTable::default(),
    };
    let rules = Rules::for_year(project.settings.year)?;
    let report = calculate(&project.statements, &project.overrides, &project.settings, &fx, &rules);
    taxmath_core::log_info!(
        "Rok {}: daň {} EUR, zdravotné odvody {}, {} upozornení",
        report.year,
        report.tax_total,
        report.health_estimate,
        report.issues.len()
    );

    let json = serde_json::to_vec_pretty(&report)?;
    if let Some(target) = &args.xlsx {
        importer::export_xlsx(&json, target)?;
    }
    if args.json {
        println!("{}", String::from_utf8(json)?);
    } else {
        println!("Rok {}, rezident SR", report.year);
        for line in &report.lines {
            println!("{:<24} {:<34} {:>14.2}", line.place, line.label, line.value);
        }
        println!("Daň z investícií: {:.2} EUR", report.tax_total);
        println!("Odhad zdravotného poistenia: {:.2} EUR", report.health_estimate);
        println!(
            "Zdaniteľné príjmy {:.2} EUR, hranica {:.2} EUR, priznanie {}",
            report.gross_taxable_income,
            report.filing_threshold,
            if report.must_file { "treba podať" } else { "podľa zadaných údajov netreba" }
        );
        for issue in &report.issues {
            let mark = match issue.severity {
                Severity::Error => "CHYBA",
                Severity::Review => "SKONTROLUJ",
                Severity::Info => "INFO",
            };
            println!("[{mark}] {}", issue.text);
        }
    }
    if !report.is_complete() {
        bail!("výsledok je neúplný, najprv vyrieš chyby");
    }
    Ok(())
}
