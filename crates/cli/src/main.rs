//! Príkazový riadok: rovnaký výpočet ako v okne, vhodný na testy a automatizáciu.

use anyhow::{Context, Result, anyhow, bail};
use clap::{Parser, ValueEnum};
use std::path::PathBuf;
use taxmath_core::fx::FxTable;
use taxmath_core::i18n::{self, pick};
use taxmath_core::prefs::Language;
use taxmath_core::project::Project;
use taxmath_core::rules::Rules;
use taxmath_core::sk::{DividendProfitYear, Severity, calculate};
use taxmath_core::{Decimal, importer, integration, net};

#[derive(Clone, Copy, ValueEnum)]
enum Lang {
    Sk,
    En,
}

/// Slovak tax on investments / Slovenská daň z investícií.
#[derive(Parser)]
#[command(name = "taxmath-cli", version)]
struct Args {
    /// Broker statements / výpisy brokerov (.csv, .xlsx, .pdf)
    statements: Vec<PathBuf>,
    /// Output language; the system language by default / jazyk výstupu
    #[arg(long)]
    lang: Option<Lang>,
    /// Project saved by the app; other options override it / projekt uložený z okna
    #[arg(long)]
    project: Option<PathBuf>,
    /// Tax year / zdaňovací rok
    #[arg(long)]
    year: Option<i32>,
    /// ECB rates (eurofxref-hist.csv) / kurzy ECB
    #[arg(long)]
    rates: Option<PathBuf>,
    /// Download ECB rates from the internet / stiahnuť kurzy ECB z internetu
    #[arg(long, conflicts_with = "rates")]
    download_rates: bool,
    /// Tax base from other income / základ dane z iných príjmov po nezdaniteľnej časti
    #[arg(long)]
    other_base: Option<Decimal>,
    /// Dividends paid from 2024 profit (10 %) / dividendy zo zisku za rok 2024
    #[arg(long)]
    dividends_2024: bool,
    /// Save the summary to .xlsx / uložiť podklady do Excelu
    #[arg(long)]
    xlsx: Option<PathBuf>,
    /// Print the whole result as JSON / vypísať celý výsledok ako JSON
    #[arg(long)]
    json: bool,
    /// error, warn, info, debug, trace
    #[arg(long, default_value = "info")]
    log_level: String,
    /// Add TaxMath to the system search and exit / pridať do vyhľadávania systému
    #[arg(long)]
    install_integration: bool,
    /// Remove TaxMath from the system search and sign-in, then exit / odstrániť zo systému
    #[arg(long)]
    remove_integration: bool,
    /// Print the registration state and exit / vypísať stav registrácie
    #[arg(long)]
    integration_status: bool,
    /// With --install-integration also start at sign-in / spúšťať aj pri prihlásení
    #[arg(long)]
    start_at_login: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    i18n::set_english(match args.lang {
        Some(Lang::Sk) => false,
        Some(Lang::En) => true,
        None => Language::System.is_english(),
    });
    taxmath_core::diag::init(taxmath_core::diag::Level::parse(&args.log_level), None, false);
    taxmath_core::diag::install_panic_hook();
    if args.integration_status || args.install_integration || args.remove_integration {
        let command = if args.install_integration {
            integration::Command::Install { start_at_login: args.start_at_login }
        } else if args.remove_integration {
            integration::Command::Remove
        } else {
            integration::Command::Status
        };
        println!("{}", integration::run_command(command).map_err(|error| anyhow!(error))?);
        return Ok(());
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
        project.statements.push(
            importer::import_statement(path)
                .with_context(|| format!("{} {}", pick("výpis", "statement"), path.display()))?,
        );
    }
    if project.statements.is_empty() {
        bail!(pick("zadaj aspoň jeden výpis alebo --project", "give at least one statement or --project"));
    }
    let mut rates = args.rates.or(project.rates_file.take());
    if args.download_rates {
        let target = integration::data_dir().join("eurofxref-hist.csv");
        net::download_rates(&target).map_err(|error| anyhow!(error))?;
        rates = Some(target);
    }
    let fx = match rates {
        Some(path) => {
            let file = std::fs::File::open(&path)
                .with_context(|| format!("{} {}", pick("kurzy", "rates"), path.display()))?;
            FxTable::from_ecb_csv(file)?
        }
        None => FxTable::default(),
    };
    if project.settings.residency != "SK" {
        bail!(pick("výpočet existuje iba pre rezidenta SR", "only Slovak tax residents are supported"));
    }
    let rules = Rules::for_year(project.settings.year)?;
    let report = calculate(&project.statements, &project.overrides, &project.settings, &fx, &rules);
    let json = serde_json::to_vec_pretty(&report)?;
    if let Some(target) = &args.xlsx {
        importer::export_xlsx(&json, target)?;
    }
    if args.json {
        println!("{}", String::from_utf8(json)?);
    } else {
        println!("{} {}", pick("Rok", "Year"), report.year);
        for line in &report.lines {
            println!("{:<24} {:<34} {:>14.2}", line.place, line.label, line.value);
        }
        println!("{}: {:.2} EUR", pick("Daň z investícií", "Investment tax"), report.tax_total);
        println!(
            "{}: {:.2} EUR",
            pick("Odhad zdravotného poistenia", "Estimated health insurance"),
            report.health_estimate
        );
        println!(
            "{} {:.2} EUR, {} {:.2} EUR: {}",
            pick("Zdaniteľné príjmy", "Taxable income"),
            report.gross_taxable_income,
            pick("hranica", "threshold"),
            report.filing_threshold,
            if report.must_file {
                pick("priznanie treba podať", "a return must be filed")
            } else {
                pick("podľa zadaných údajov netreba podať", "no return needed based on the entered data")
            }
        );
        for issue in &report.issues {
            let mark = match issue.severity {
                Severity::Error => pick("CHYBA", "ERROR"),
                Severity::Review => pick("SKONTROLUJ", "CHECK"),
                Severity::Info => "INFO",
            };
            println!("[{mark}] {}", issue.text);
        }
    }
    if !report.is_complete() {
        bail!(pick(
            "výsledok je neúplný, najprv vyrieš chyby",
            "the result is incomplete, resolve the errors first"
        ));
    }
    Ok(())
}
