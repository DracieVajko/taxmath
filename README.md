# TaxMath

[![CI](https://github.com/DracieVajko/taxmath/actions/workflows/ci.yml/badge.svg)](https://github.com/DracieVajko/taxmath/actions/workflows/ci.yml)
[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

Vypočíta slovenskú daň z investícií z výpisov brokerov a pripraví podklady k priznaniu.
Všetko beží v tvojom počítači. *(English below.)*

![Výsledok](docs/screenshots/03-vysledok.png)

> **Experimentálny nástroj, nie daňové poradenstvo.** Počíta iba pre daňového rezidenta SR,
> za roky 2025 a 2026. Výsledok pred podaním skontroluj podľa zákona alebo s poradcom.

## Stiahnutie

Na stránke [Releases](https://github.com/DracieVajko/taxmath/releases) si vyber inštalátor pre svoj systém
alebo prenosný archív (rozbaľ a spusti). Nič iné netreba inštalovať. Ak tam ešte žiadne vydanie nie je, dá sa aplikácia
[zostaviť zo zdrojov](#build-from-source).

| Systém | Inštalátor | Prenosný archív |
| --- | --- | --- |
| Windows 10 a 11 | `TaxMath-windows-x64-setup.exe` | `TaxMath-windows-x64.zip` |
| Linux (x64), Debian/Ubuntu | `TaxMath-linux-x64.deb` | `TaxMath-linux-x64.tar.gz` |
| macOS, Apple Silicon | `TaxMath-macos-arm64.dmg` | `TaxMath-macos-arm64.tar.gz` |
| macOS, Intel | `TaxMath-macos-x64.dmg` | `TaxMath-macos-x64.tar.gz` |

Programy nie sú podpísané plateným certifikátom, systém preto pri prvom spustení zobrazí upozornenie.
Čo s ním a ako si overiť súbor, je v [návode na inštaláciu](docs/INSTALLATION.md).

## Ako to funguje

1. **Výpisy**: pridaj súbory od brokera, prípadne jedným klikom stiahni kurzy ECB.
2. **Kontrola**: vyrieš chyby, doplň svoje údaje a pozri zaradenie papierov.
3. **Výsledok**: daň, odhad zdravotného poistenia a z čoho sa skladajú.
4. **Podanie**: riadky priznania typu B, termíny a podklady do Excelu.

Podrobne v [návode na používanie](docs/NAVOD.md). Na vyskúšanie je v aplikácii ukážka s vymyslenými údajmi.

| Výpisy | Kontrola | Podanie |
| --- | --- | --- |
| ![Výpisy](docs/screenshots/01-vypisy.png) | ![Kontrola](docs/screenshots/02-kontrola.png) | ![Podanie](docs/screenshots/04-podanie.png) |

---

## English

TaxMath calculates Slovak tax on investments from broker statements and prepares the numbers for the
type B return. It is experimental, not tax advice, and covers only Slovak tax residents for 2025 and 2026.
The app is available in Slovak and English.

**Install:** download the archive for your system from [Releases](https://github.com/DracieVajko/taxmath/releases),
unpack it and start TaxMath. See [installation](docs/INSTALLATION.md) and the [user manual](docs/USER_MANUAL.md).

### What it reads

- Trading 212: PDF Activity and Transactions Statement, Invest CSV, CFD CSV
- Revolut: PDF Profit and Loss Statement of each account
- eToro: Account Statement `.xlsx`
- XTB: history export `.xlsx`
- Interactive Brokers: Activity Statement `.csv` in English
- anything else through a [simple CSV or XLSX](docs/VLASTNE-CSV.md)

Rows it does not understand are reported as errors, never silently skipped.

### What it calculates

- FIFO or weighted average, each purchase and sale converted at the ECB rate of its own day
- the exemption after one year of holding on a regulated market and the yearly exemption of 500 €
- progressive rates on top of other income, 19 % on interest, 7 % or 10 % on dividends with a credit for foreign tax
- crypto and derivatives as separate types of income, stock splits
- an estimate of health insurance and the duty to file

The rules, their sources and open questions are in [docs/PRAVIDLA.md](docs/PRAVIDLA.md) (Slovak).
Notes on 33 other countries in [docs/research](docs/research/README.md) are unverified AI-assisted research;
the app never calculates tax from them.

### Command line

```bash
taxmath-cli --lang en --year 2026 --download-rates --xlsx summary.xlsx statement.pdf
```

It exits with an error when required data is missing. `taxmath-cli --help` lists all options.

### Build from source

Rust 1.92 or newer and Python 3.11 or newer:

```bash
git clone https://github.com/DracieVajko/taxmath.git
cd taxmath
python -m venv python/.venv
python/.venv/Scripts/python -m pip install -r python/requirements-dev.txt   # .venv/bin/python elsewhere
cargo run --release -p taxmath-gui
```

```bash
cargo test --workspace
python/.venv/Scripts/python -m pytest python/tests
```

```
crates/core    calculation, exchange rates, rules, updates, system integration
crates/gui     the window
crates/cli     command line
python         statement readers, Excel export, assistant
packaging      icons and scripts that build the downloads
samples        invented statements and project
```

### Privacy and security

Statements stay on the computer and there is no telemetry. The app goes online only for ECB rates, for new versions
and for the optional assistant: [docs/PRIVACY.md](docs/PRIVACY.md), [SECURITY_AUDIT_REPORT.md](SECURITY_AUDIT_REPORT.md).

## License

MIT, see [LICENSE](LICENSE).
