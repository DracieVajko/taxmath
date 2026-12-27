# User manual

Slovenská verzia: [NAVOD.md](NAVOD.md)

Four steps on the left guide you; each shows whether it is done or needs attention. To look around first, choose
**Try the demo** on the opening screen. Its data is made up.

## 1. Statements

Drag files into the window or choose them. You need the **whole history of the account**, not just one year: without the
original purchase neither the profit nor the holding period can be found. Statements may overlap, the same transaction is
counted once. Supported files are listed in the [README](../README.md#what-it-reads).

Currencies other than the euro need ECB rates. The app tells you and downloads them with one click.

## 2. Check

- **To resolve**: errors must be fixed, otherwise the result is incomplete. Below them are points you decide.
- **Your details**: residency, tax base from other income, health insurance, dividends and the calculation method.
- **Instruments**: type, country and whether it is listed. Statements often do not say that a security is an ETF; the app
  only points such securities out and you decide. Search first to mark several at once.

## 3. Result

Investment tax on top of other income, the duty to file and an estimate of health insurance. Individual sales can be
expanded with dates, income and expenses in euros.

## 4. Filing

Lines of the type B return, deadlines and steps. **Save the summary to Excel** creates a workbook with all sales,
dividends and notices. The app does not submit the return.

## Project

Save your work from the menu at the top left (`Ctrl+S`). A project is one `.json` file with statements, corrections and
details. It contains personal financial data.

## Assistant

Optional. It connects to an OpenAI-compatible service or to a server on this computer and receives the question, the
result summary and the documents you add. The key is not stored.

## Settings

Theme, colour, size, reduced motion, language, updates, Start menu, start at sign-in and the activity log. They save
themselves.

## What the app cannot do

- options, government bonds, staking and airdrops, employer shares, long-term investment saving
- transfers of securities between brokers and corporate actions other than stock splits
- business assets, other tax residencies, electronic filing
- years other than 2025 and 2026

Revolut pairs sales with purchases itself (FIFO), so the weighted average does not apply to it. Its account statement is not
needed: it has no ISIN or withheld tax and the app refuses it. The robo-advisor statement does not include fees.

Statements other than the Trading 212 and Revolut PDFs are verified only on made-up samples. Compare the first result with
the broker's totals.
