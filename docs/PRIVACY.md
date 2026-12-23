# Privacy and data handling

TaxMath is a local tool. It has no telemetry, no analytics and no update
checker.

## What stays on your computer

- Broker statements you import (PDF, CSV, XLSX).
- Saved project JSON (transactions, overrides, settings).
- Exchange rate CSV and exported Excel workbooks.
- Logs in `logs/taxmath.log` inside the working directory.

Statements and projects contain personal financial data. They are deliberately
excluded by `.gitignore`; never commit them to a public repository.

## What leaves your computer

1. **ECB exchange rates** – only when you click *Download from ECB* (or run
   `run_rates.py`). It downloads
   `https://www.ecb.europa.eu/stats/eurofxref/eurofxref-hist.zip`.
2. **Assistant** – only when you press *Send*. The app sends your question,
   the text of documents you added on the Assistant screen, and a short
   summary of the computed result to the endpoint you configured (default
   `https://api.openai.com/v1`). The endpoint must be `https://`, or `http://`
   only for localhost. The API key is sent in the `Authorization` header.
   Without an external endpoint, no assistant request is made.
3. No other network connections are made by the application.

## API key

The assistant API key is **not saved into the project JSON**. It is kept only
for the current run, or read from `TAXMATH_API_KEY` / `OPENAI_API_KEY`. The key
is never written to logs. Logs record only the endpoint host and whether the
request succeeded.

## Removing data

Delete the project JSON, the imported statement files, exported workbooks and
`logs/` folder. The application keeps no hidden copies elsewhere.
