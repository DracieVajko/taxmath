# TaxMath

[![License: MIT](https://img.shields.io/badge/License-MIT-green.svg)](LICENSE)

Local desktop tool for **investment tax math** — imports broker statements,
matches purchase lots, converts currencies with ECB rates, computes tax and
health-insurance estimates and prepares supporting worksheets and Slovak type B
return lines. Rust core and GUI (egui), Python importers/exporters.

> ## ⚠️ Experimental software — not tax advice
>
> This project is experimental and provided **as is**, without warranty.
> Only the **Slovak resident (SK) rules** are implemented and partly verified.
> Other countries shown in the app are **AI-assisted research notes only** —
> they may be incomplete, outdated or wrong. Nothing in this repository is
> legal or tax advice. Always verify the result against the law, official
> guidance or a qualified tax adviser before filing.
>
> Imported data stays local. The app has no telemetry.

## Screenshots

All screenshots use the bundled **synthetic demo project** (invented names and
amounts), not real user data.

| Result | Statements |
| --- | --- |
| ![Result](docs/screenshots/01-result.png) | ![Statements](docs/screenshots/02-statements.png) |

| Instruments | Settings |
| --- | --- |
| ![Instruments](docs/screenshots/03-instruments.png) | ![Settings](docs/screenshots/04-settings.png) |

| Assistant | How to file |
| --- | --- |
| ![Assistant](docs/screenshots/05-assistant.png) | ![How to file](docs/screenshots/06-how-to-file.png) |

## Features

- **Broker imports** (no manual retyping):
  - Trading 212 — PDF Activity Statement and PDF Transactions Statement,
    plus Invest CSV and CFD CSV
  - eToro Account Statement `.xlsx`
  - XTB history export `.xlsx`
  - Interactive Brokers Activity Statement `.csv` (English)
  - custom CSV / XLSX with a simple documented header
- **Strict parsing** — unknown columns or rows never disappear silently; they
  are reported as errors and the result is marked incomplete.
- **Tax core (SK)** — FIFO or weighted average, more-than-one-year test
  (calendar dates), 19/25/30/35 % brackets with other income, 7 %/10 %
  dividend rates with per-country credit (max 15 % treaty cap, capped by
  Slovak tax), 500 € annual securities exemption, 16 % health-insurance
  estimate, crypto and derivatives buckets, stock splits, ECB daily or annual
  average FX conversion.
- **Instruments** — manual overrides per ISIN (type, regulated market, country)
  with suggestions and bulk marking; corrections are remembered.
- **Experimental countries** — research summaries for 33 countries in
  `docs/research/` and in **Settings → Country and rules**. Calculation for
  non-SK residencies is intentionally not enabled; only research is shown.
- **Assistant (optional, BYO endpoint)** — connect an OpenAI-compatible
  endpoint (OpenAI, Unsloth `http://localhost:8000/v1`, local server) and ask
  questions using your documents and the computed result. Non-local endpoints
  require HTTPS. The API key is kept for the session only or read from
  `TAXMATH_API_KEY` / `OPENAI_API_KEY`; it is never saved to the project.
- **Excel export** — supporting worksheets (summary, return lines, disposals,
  dividends, per-country credit, warnings); text from statements is escaped so
  it cannot run as a formula.
- **Update from GitHub** button in the header — downloads the latest repo files and keeps personal data untouched; restart the app after updating.
- **Findable in system search** — a release build registers itself so typing "TaxMath" in the Windows Start search, Spotlight or a Linux launcher opens the app; optional start-at-sign-in (off by default) in **Settings → System and startup**. Entries are plain removable files, no registry pollution; see [docs/INSTALLATION.md](docs/INSTALLATION.md).
- **Dark/light theme**, **English/Slovak UI** (English default), **file logs**
  in `logs/taxmath.log` and a diagnostics panel.
- **Privacy** — all data stays in local files; see [docs/PRIVACY.md](docs/PRIVACY.md).

## Installation

Requirements: Rust 1.92+ (Cargo) and Python 3.11+.

```bash
git clone https://github.com/DracieVajko/taxmath.git
cd taxmath

# Python environment (Windows PowerShell)
cd python
python -m venv .venv
.venv\Scripts\python -m pip install -r requirements.txt
cd ..

# Run desktop app
cargo run --release -p taxmath-gui
```

Linux/macOS: use `python3` and `.venv/bin/python`.

Try the synthetic demo:

```bash
cargo run --release -p taxmath-gui -- samples/DEMO-projekt.json
```

More details: [docs/INSTALLATION.md](docs/INSTALLATION.md).

## Command line

```bash
cargo run --release -p taxmath-cli -- --year 2026 \
  --rates eurofxref-hist.csv --xlsx podklady.xlsx statement.pdf
```

Flags: `--project FILE`, `--json`, `--other-base EUR`, `--dividends-2024`,
`--log-level error|warn|info|debug|trace`. The CLI exits with an error when
required data is missing. See `--help`. Both binaries also accept
`--install-integration [--start-at-login]`, `--remove-integration` and
`--integration-status` to manage system-search registration.

## Usage

1. Open **Statements** and add broker files (or drop them into the window).
2. Download ECB rates (**Download from ECB**) or load `eurofxref-hist.csv`.
3. Check **Instruments** — approve suggestions or override ETF/ETC type,
   regulated market and country.
4. Fill in **Settings** — year, residency (SK calculates), taxpayer status,
   other income tax base, health insurance, dividend/ETF treatment, cost/FX
   method.
5. Read **Result** — tax, health estimate, filing threshold, buckets, review
   warnings, return lines, disposals.
6. Use **How to file** for deadlines and next steps. The app never submits a
   return.

Full guide: [docs/USER_MANUAL.md](docs/USER_MANUAL.md).

## Supported countries and rules

- **Slovakia (SK)** — implemented and tested (`crates/core/src/sk.rs`,
  `crates/core/rules/sk-2025.toml`, `sk-2026.toml`). See
  [docs/PRAVIDLA.md](docs/PRAVIDLA.md).
- **Other countries** — research notes only (33 countries, AI-assisted, with
  sources and unverified items) in [docs/research/](docs/research/) and
  [docs/COUNTRIES.md](docs/COUNTRIES.md). The app shows them in Settings but
  refuses to compute a non-SK tax result. Sources of the research are recorded
  per country; treat everything there as unverified.

## Project structure

```
crates/core         calculation core: model, FX, FIFO, SK rules, countries, diagnostics
crates/core/rules   SK TOML rule tables per year + countries.json research summary
crates/gui          desktop UI (egui/eframe), i18n catalogue, screenshots source
crates/cli          command line
python              broker importers, Excel export, ECB rates, assistant bridge
samples             synthetic demo statements and project
docs                installation, user manual, privacy, rules, research, screenshots
```

## Tests

```bash
cargo test --workspace
python/.venv/Scripts/python -m pytest python/tests   # or .venv/bin/python
```

## Privacy and security

- Statements and projects contain personal financial data. Never commit them:
  `.gitignore` excludes common exports, projects, `data/`, PDFs, logs and the
  Python venv.
- No telemetry. Network is used only for the ECB rate download and for the
  optional assistant endpoint you configure.
- The assistant key is not persisted in the project. Logs go to
  `logs/taxmath.log` inside the working directory.
- See [docs/PRIVACY.md](docs/PRIVACY.md) and
  [SECURITY_AUDIT_REPORT.md](SECURITY_AUDIT_REPORT.md).

## License

MIT — see [LICENSE](LICENSE).
