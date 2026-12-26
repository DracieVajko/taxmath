//! Celý reťazec na ukážkových výpisoch: Python import, výpočet, Excel.

use std::path::{Path, PathBuf};
use std::process::Command;

fn sample(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../samples").join(name)
}

#[test]
fn demo_statements_give_hand_calculated_result() {
    let xlsx = std::env::temp_dir().join(format!("taxmath-{}.xlsx", std::process::id()));
    let output = Command::new(env!("CARGO_BIN_EXE_taxmath-cli"))
        .args(["--lang", "sk", "--year", "2026", "--other-base", "20000", "--json", "--rates"])
        .arg(sample("DEMO-kurzy.csv"))
        .arg("--xlsx")
        .arg(&xlsx)
        .args([
            sample("DEMO-trading212.csv"),
            sample("DEMO-etoro.xlsx"),
            sample("DEMO-xtb.xlsx"),
            sample("DEMO-ibkr.csv"),
            sample("DEMO-vlastne.csv"),
        ])
        .output()
        .unwrap();
    assert!(output.status.success(), "{}", String::from_utf8_lossy(&output.stderr));
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let amount = |path: &str| -> f64 { report.pointer(path).unwrap().as_str().unwrap().parse().unwrap() };
    assert_eq!(amount("/securities/income") - amount("/securities/expense"), 446.25);
    assert_eq!(amount("/securities/base"), 0.0);
    assert_eq!(amount("/derivatives/base"), 238.0);
    assert_eq!(amount("/crypto/base"), 476.0);
    assert_eq!(amount("/tax_dividends"), 0.56);
    assert_eq!(amount("/tax_total"), 147.91);
    assert_eq!(amount("/health_estimate"), 124.08);
    assert!(xlsx.is_file());
    std::fs::remove_file(xlsx).unwrap();
}

#[test]
fn incomplete_history_exits_with_error() {
    let output = Command::new(env!("CARGO_BIN_EXE_taxmath-cli"))
        .args(["--lang", "sk", "--year", "2026"])
        .arg(sample("DEMO-ibkr.csv"))
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stdout).contains("chýba kurz USD"));
}

#[test]
fn english_output_has_no_slovak_errors() {
    let output = Command::new(env!("CARGO_BIN_EXE_taxmath-cli"))
        .args(["--lang", "en", "--year", "2026"])
        .arg(sample("DEMO-ibkr.csv"))
        .output()
        .unwrap();
    let text = String::from_utf8_lossy(&output.stdout).into_owned();
    assert!(text.contains("missing exchange rate USD"), "{text}");
    // Miesta v tlačive ostávajú slovenské, samotné tlačivo inú verziu nemá.
    let messages = text.lines().filter(|line| !line.starts_with(['P', 'T', 'r']));
    let slovak = |line: &str| line.chars().any(|c| "áäčďéíľňóôŕšťúýž".contains(c));
    assert_eq!(messages.filter(|line| slovak(line)).count(), 0, "{text}");
}
