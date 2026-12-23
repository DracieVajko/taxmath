"""Vytvorí VYMYSLENÉ výpisy a kurzy na vyskúšanie aplikácie. Žiadne skutočné obchody."""

import csv
import json
import subprocess
import sys
from datetime import date, datetime, timedelta
from pathlib import Path

from openpyxl import Workbook

HERE = Path(__file__).resolve().parent


def write_csv(name, rows):
    with (HERE / name).open("w", newline="", encoding="utf-8") as handle:
        csv.writer(handle).writerows(rows)


def rates():
    rows = [["Date", "USD", "GBP", "CZK"]]
    day = date(2026, 12, 23)
    while day >= date(2023, 1, 2):
        if day.weekday() < 5:
            rows.append([day.isoformat(), "1.2500", "0.8000", "25.000"])
        day -= timedelta(days=1)
    write_csv("DEMO-kurzy.csv", rows)


def trading212():
    header = ["Action", "Time", "ISIN", "Ticker", "Name", "No. of shares", "Price / share",
              "Currency (Price / share)", "Exchange rate", "Result", "Currency (Result)", "Total",
              "Currency (Total)", "Withholding tax", "Currency (Withholding tax)", "Notes", "ID",
              "Currency conversion fee", "Currency (Currency conversion fee)"]

    def row(action, time, isin="", ticker="", name="", shares="", total="", tax="", tax_cur="",
            ident="", fee=""):
        return [action, time, isin, ticker, name, shares, "", "", "", "", "", total, "EUR", tax,
                tax_cur, "", ident, fee, "EUR" if fee else ""]

    acme = ("US0000000001", "ACME", "Acme Demo Inc")
    world = ("IE0000000002", "WRLD", "Demo World UCITS ETF Dist")
    write_csv("DEMO-trading212.csv", [
        header,
        row("Deposit", "2024-01-02 08:00:00", total="10000.00", ident="D1"),
        row("Market buy", "2024-01-10 15:30:00", *acme, "10", "1001.50", ident="E1", fee="1.50"),
        row("Market buy", "2025-06-10 15:30:00", *acme, "10", "1501.50", ident="E2", fee="1.50"),
        row("Market buy", "2025-02-03 09:00:00", *world, "20", "2000.00", ident="E3"),
        row("Dividend (Dividend)", "2026-03-16 10:00:00", *acme, "20", "68.00", "15.00", "USD"),
        row("Dividend (Dividend)", "2026-03-20 10:00:00", *world, "20", "50.00"),
        row("Interest on cash", "2026-04-01 02:00:00", total="10.00", ident="I1"),
        row("Market sell", "2026-05-04 15:45:00", *acme, "15", "3297.00", ident="E4", fee="3.00"),
    ])


def etoro():
    book = Workbook()
    book.active.title = "Account Summary"
    closed = book.create_sheet("Closed Positions")
    closed.append(["Position ID", "Action", "Long / Short", "Amount", "Units", "Open Date", "Close Date",
                   "Leverage", "Profit(USD)", "Overnight Fees and Dividends", "Type", "ISIN"])
    closed.append(["1001", "Buy Demo Motors", "Long", "1000.00", "10", "15/01/2026 14:30:00",
                   "15/07/2026 15:00:00", "1", "(250.00)", "0.00", "Stocks", "US0000000003"])
    closed.append(["1002", "Buy Gold", "Long", "500.00", "2", "02/02/2026 10:00:00",
                   "10/02/2026 10:00:00", "20", "375.00", "(12.50)", "CFD", ""])
    closed.append(["1003", "Buy Bitcoin", "Long", "1000.00", "0.02", "05/01/2024 10:00:00",
                   "01/09/2026 10:00:00", "1", "600.00", "0.00", "Crypto", ""])
    book.create_sheet("Account Activity").append(["Date", "Type", "Details", "Amount", "Units"])
    dividends = book.create_sheet("Dividends")
    dividends.append(["Date of Payment", "Instrument Name", "Net Dividend Received (USD)",
                      "Withholding Tax Rate (%)", "Withholding Tax Amount (USD)", "Position ID", "Type", "ISIN"])
    dividends.append(["20/03/2026", "Demo Motors", "10.00", "0 %", "0.00", "1001", "Stocks", "GB0000000004"])
    book.save(HERE / "DEMO-etoro.xlsx")


def xtb():
    book = Workbook()
    closed = book.active
    closed.title = "CLOSED POSITION HISTORY"
    closed.append([None, "Name and surname", "Account", "Currency"])
    closed.append([None, "Demo", "000", "EUR"])
    closed.append([])
    closed.append(["Position", "Symbol", "Type", "Volume", "Open time", "Open price", "Close time",
                   "Close price", "Purchase value", "Sale value", "Margin", "Commission", "Swap",
                   "Rollover", "Gross P/L", "Comment"])
    closed.append([2001, "DEMO.DE", "BUY", 5, datetime(2026, 1, 5, 9), 40, datetime(2026, 3, 5, 9), 60,
                   200, 300, 0, 0, 0, 0, 100, ""])
    closed.append([2002, "OIL.WTI", "SELL", 0.1, datetime(2026, 2, 1, 9), 70, datetime(2026, 2, 3, 9), 75,
                   700, 750, 70, 0, -2, 0, -50, ""])
    cash = book.create_sheet("CASH OPERATION HISTORY")
    cash.append(["ID", "Type", "Time", "Symbol", "Comment", "Amount"])
    cash.append([1, "deposit", datetime(2026, 1, 1, 9), None, "", 1000])
    cash.append([2, "DIVIDENT", datetime(2026, 2, 16, 9), "DEMO.DE", "DEMO.DE EUR 4.0000/ SHR", 20])
    cash.append([3, "Withholding Tax", datetime(2026, 2, 16, 9), "DEMO.DE", "DEMO.DE EUR WHT 26%", -5.27])
    cash.append([4, "Free-funds Interest", datetime(2026, 3, 1, 9), None, "", 1.5])
    book.save(HERE / "DEMO-xtb.xlsx")


def ibkr():
    write_csv("DEMO-ibkr.csv", [
        ["Statement", "Header", "Field Name", "Field Value"],
        ["Statement", "Data", "Title", "Activity Statement"],
        ["Trades", "Header", "DataDiscriminator", "Asset Category", "Currency", "Symbol", "Date/Time",
         "Quantity", "T. Price", "C. Price", "Proceeds", "Comm/Fee", "Basis", "Realized P/L", "MTM P/L", "Code"],
        ["Trades", "Data", "Order", "Stocks", "USD", "DEMX", "2026-01-12, 10:00:00", "10", "50", "50",
         "-500", "-1.25", "501.25", "0", "0", "O"],
        ["Trades", "Data", "Order", "Stocks", "USD", "DEMX", "2026-06-12, 10:00:00", "-10", "75", "75",
         "750", "-1.25", "-501.25", "247.5", "0", "C"],
        ["Dividends", "Header", "Currency", "Date", "Description", "Amount"],
        ["Dividends", "Data", "USD", "2026-04-15", "DEMX(US0000000005) Cash Dividend USD 1.00 per Share", "10"],
        ["Dividends", "Data", "Total", "", "", "10"],
        ["Withholding Tax", "Header", "Currency", "Date", "Description", "Amount", "Code"],
        ["Withholding Tax", "Data", "USD", "2026-04-15",
         "DEMX(US0000000005) Cash Dividend USD 1.00 per Share - US Tax", "-1.5", ""],
        ["Financial Instrument Information", "Header", "Asset Category", "Symbol", "Description", "Conid",
         "Security ID", "Listing Exch", "Multiplier", "Type", "Code"],
        ["Financial Instrument Information", "Data", "Stocks", "DEMX", "DEMO X CORP", "1", "US0000000005",
         "NASDAQ", "1", "COMMON", ""],
    ])


def generic():
    header = ["time", "type", "asset", "symbol", "isin", "name", "quantity", "amount", "currency", "fee",
              "fee_currency", "tax", "tax_currency", "country", "id", "broker"]
    broker = "Kryptoburza DEMO"
    write_csv("DEMO-vlastne.csv", [
        header,
        ["2026-02-01 10:00:00", "buy", "crypto", "BTC", "", "Bitcoin", "0.1", "5000", "EUR", "5", "EUR", "", "", "", "k1", broker],
        ["2026-03-01 10:00:00", "sell", "crypto", "BTC", "", "Bitcoin", "0.04", "2400", "EUR", "2", "EUR", "", "", "", "k2", broker],
        ["2026-03-01 10:00:00", "buy", "crypto", "ETH", "", "Ether", "1", "2400", "EUR", "", "", "", "", "", "k3", broker],
        ["2026-10-01 10:00:00", "sell", "crypto", "ETH", "", "Ether", "1", "2000", "EUR", "", "", "", "", "", "k4", broker],
    ])


def project():
    """Projekt s načítanými výpismi, otvorí sa priamo v okne."""
    script = HERE.parent / "python" / "run_import.py"
    names = ("DEMO-trading212.csv", "DEMO-etoro.xlsx", "DEMO-xtb.xlsx", "DEMO-ibkr.csv", "DEMO-vlastne.csv")
    statements = [
        json.loads(subprocess.run([sys.executable, "-I", script, HERE / name],
                                  capture_output=True, check=True).stdout)
        for name in names
    ]
    data = {"version": 1, "settings": {"year": 2026, "other_tax_base": "20000"},
            "statements": statements, "rates_file": "DEMO-kurzy.csv"}
    (HERE / "DEMO-projekt.json").write_text(json.dumps(data, ensure_ascii=False, indent=1), encoding="utf-8")


if __name__ == "__main__":
    for build in (rates, trading212, etoro, xtb, ibkr, generic, project):
        build()
