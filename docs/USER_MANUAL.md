# User manual

> **Experimental software.** It is not tax advice. Only the Slovak residency
> rules are implemented and tested; other countries are AI research estimates
> and may be wrong. Always check the result against the law, official guidance
> or a tax adviser before filing.

## Updates

The **Update from GitHub** button in the header downloads the latest source
files from `https://github.com/DracieVajko/taxmath` and updates the application
folder. Personal files (projects, statements, `data/`, `logs/`, Python venv)
are untouched. When git is available it uses `git pull --ff-only`, otherwise
it downloads the repository ZIP and replaces only repository files. Restart
the app after updating.

## Quick start

1. Open the app and choose **Statements → Add more statements** (or drop
   files into the window). Supported inputs: Trading 212 PDF/CSV, eToro and
   XTB XLSX, Interactive Brokers CSV, and your own CSV/XLSX.
2. Load ECB rates: **Statements → Download from ECB** or **Load file**.
3. Review instruments in **Instruments**: type, regulated market and source
   country can be corrected per ISIN; corrections are remembered.
4. Fill in **Settings**: year, residency, taxpayer status, other income base,
   health insurance, dividend options, cost method and FX method.
5. Open **Result**: tax, estimated health contribution, filing duty, buckets,
   warnings and the lines of the Slovak type B return.
6. Use **How to file** for deadlines and steps. The app never submits the
   return itself.

## Screens

### Result

Shows the total investment tax, estimated health insurance contribution,
filing threshold, taxable income buckets, dividends, interest, review items
and return lines. Negative taxable securities result is not carried forward.

### Statements

Lists imported files, unresolved rows and ECB rates. Overlapping exports are
de-duplicated by transaction ID. Unknown rows are never silently ignored;
they are reported as errors and the result is marked incomplete.

### Instruments

The PDF statement contains only a ticker and ISIN, not the fund name, so ETF
detection is a suggestion. Use the bulk buttons after filtering (for example
filter `IE00`) to mark selected instruments as ETF, ETC/ETN or Stock. Manual
overrides have priority and apply to future imports.

### Settings

- **Taxpayer**: tax year, tax residency, taxpayer status (employee, student,
  self-employed, self-payer, pensioner, unemployed, other), app language.
- **Health insurance**: insured in Slovakia, disability half rate, insurer.
- **Other income**: tax base from other income (salary after contributions
  and non-taxable part) and gross non-investment income for the filing test.
- **Dividends**: profit year (7 % standard, 10 % for 2024 profit) and ETF
  distribution treatment.
- **Method**: FIFO or weighted average; daily ECB rate or annual average.
- **Assistant connection**: OpenAI-compatible endpoint, model and API key.
- **Logging and diagnostics**: log level, open log folder, copy diagnostics,
  recent log lines, egui hover debug.
- **System and startup**: whether TaxMath appears in the system search
  (Windows Start search, Spotlight, Linux app launcher) and whether it starts
  at sign-in (off by default). The toggles reflect the actual files on disk
  and show their paths — standard shortcuts you can also delete manually
  (e.g. the Windows Startup folder); the app notices on the next start and
  adjusts. Details and headless flags: [INSTALLATION.md](INSTALLATION.md).
- **Country and rules (research)**: research summary for the selected
  country; calculation is implemented only for Slovakia. Other countries are
  shown for information and flagged experimental.

### Assistant

Ask questions about your tax situation. Answers use the computed result and
the documents you add on the Assistant screen (PDF, XLSX, CSV, MD, TXT).
The endpoint can be OpenAI or any compatible local server such as Unsloth
(`http://localhost:8000/v1`); non-local endpoints require HTTPS. The API key
is kept for the session only, or read from `TAXMATH_API_KEY` / `OPENAI_API_KEY`.

### How to file

Deadlines, variable symbol and a step-by-step checklist for the Slovak type B
return. Line numbers currently come from the 2025 form and must be compared
with the current form.

## Supported input formats

| Broker | File | Content |
| --- | --- | --- |
| Trading 212 Invest | CSV | buys, sells, dividends, interest, fees |
| Trading 212 | PDF Activity Statement and Transactions Statement | trades, stock splits, dividends, interest, fees |
| Trading 212 CFD | CSV | position results (header names not verified) |
| eToro | Account Statement XLSX | closed positions, CFDs, crypto, dividends, interest |
| XTB | history export XLSX | closed positions, CFDs, dividends, interest |
| Interactive Brokers | Activity Statement CSV (EN) | trades, dividends, withholding tax, interest |
| Others | custom CSV/XLSX | see `docs/VLASTNE-CSV.md` |

## Limitations

- Not implemented: options, government bonds (§ 51ea), staking/airdrops,
  employer shares, long-term investment saving, transfers between brokers,
  corporate actions other than stock splits, CFD/Crypto PDF accounts, business
  assets, electronic filing.
- Non-SK residency calculation is not implemented; only research rules are
  displayed.
- Importers other than the Trading 212 PDF are verified on synthetic samples;
  compare the first result with broker totals.
- Tax rules are versioned by year; only 2025 and 2026 SK rules exist.

## Privacy

Statements and projects stay local. See [PRIVACY.md](PRIVACY.md). Never commit
personal projects or statements; logs are written to `logs/taxmath.log`.
