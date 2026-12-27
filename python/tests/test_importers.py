import json
import subprocess
import sys
from decimal import Decimal
from pathlib import Path

import pytest

ROOT = Path(__file__).resolve().parents[1]
sys.path.insert(0, str(ROOT))

from taxmath_import.common import ImportFailure, classify, money, parse_decimal, parse_time  # noqa: E402
from taxmath_import.detect import load  # noqa: E402

SAMPLES = ROOT.parent / "samples"
T212 = "Action,Time,ISIN,Ticker,Name,No. of shares,Total,Currency (Total),ID\n"


def write(tmp_path, content, name="vypis.csv"):
    path = tmp_path / name
    path.write_text(content, encoding="utf-8")
    return path


@pytest.mark.parametrize(("raw", "expected"), [
    ("1,234.56", "1234.56"), ("(12.50)", "-12.50"), ("$ 5", "5"), ("1\u00a0000", "1000"), (3.5, "3.5"),
])
def test_decimal(raw, expected):
    assert parse_decimal(raw) == Decimal(expected)


@pytest.mark.parametrize("raw", ["", "abc", "1.2.3", "NaN", "Infinity", None])
def test_bad_decimal_is_an_error_not_zero(raw):
    with pytest.raises(ImportFailure):
        parse_decimal(raw)


def test_day_month_order():
    assert parse_time("05/01/2024 10:00:00").month == 1
    with pytest.raises(ImportFailure):
        parse_time("01-05-24")


def test_pence_become_pounds():
    assert money(Decimal("150"), "GBX") == {"amount": "1.5", "currency": "GBP"}


@pytest.mark.parametrize(("isin", "name", "asset"), [
    ("IE00B4L5Y983", "iShares Core MSCI World", "etf"), ("IE00B4ND3602", "iShares Physical Gold ETC", "etc"),
    ("US0378331005", "Apple", "stock"), ("IE00BTN1Y115", "Medtronic", "stock"),
])
def test_classify(isin, name, asset):
    assert classify(isin, name) == asset


@pytest.mark.parametrize(("name", "broker", "events"), [
    ("DEMO-trading212.csv", "Trading 212", 7), ("DEMO-etoro.xlsx", "eToro", 4), ("DEMO-xtb.xlsx", "XTB", 4),
    ("DEMO-ibkr.csv", "Interactive Brokers", 3), ("DEMO-vlastne.csv", "Kryptoburza DEMO", 4),
])
def test_samples_are_recognised_without_loss(name, broker, events):
    statement = load(SAMPLES / name)
    assert (statement.broker, len(statement.events), statement.skipped) == (broker, events, [])


def test_trading212_fee_is_separated_from_total():
    buy = load(SAMPLES / "DEMO-trading212.csv").events[0]
    assert buy["amount"]["amount"] == "1000"
    assert buy["fees"] == [{"amount": "1.5", "currency": "EUR"}]


def test_unknown_action_is_reported(tmp_path):
    statement = load(write(tmp_path, T212 + "Stock split open,2025-01-02 10:00:00,US1,A,A,1,,,\nMystery,2025-01-02 10:00:00,,,,,1,EUR,\n"))
    assert [s["important"] for s in statement.skipped] == [True, True]


def test_overlapping_exports_give_same_ids_and_keep_real_twins(tmp_path):
    line = "Dividend (Dividend),2025-01-02 10:00:00,US0378331005,A,A,1,1.00,EUR,\n"
    first = load(write(tmp_path, T212 + line + line, "a.csv"))
    second = load(write(tmp_path, T212 + line, "b.csv"))
    ids = [e["id"] for e in first.events]
    assert len(set(ids)) == 2
    assert second.events[0]["id"] in ids


def test_dollar_ibkr_withholding_is_joined():
    dividend = next(e for e in load(SAMPLES / "DEMO-ibkr.csv").events if e["kind"] == "dividend")
    assert dividend["tax_withheld"] == {"amount": "1.5", "currency": "USD"}
    assert dividend["country"] == "US"


def test_unrecognised_files_are_refused(tmp_path):
    for content, name in (("a,b\n1,2\n", "x.csv"), ("", "e.csv"), ("x", "x.pdf"), ("nie zip", "x.xlsx")):
        with pytest.raises(ImportFailure):
            load(write(tmp_path, content, name))


def test_script_prints_versioned_json():
    run = subprocess.run(
        [sys.executable, "-I", str(ROOT / "run_import.py"), str(SAMPLES / "DEMO-trading212.csv")],
        capture_output=True, check=True)
    assert json.loads(run.stdout)["schema"] == 1


def test_export_does_not_create_formulas():
    from run_export import cell_value

    assert cell_value("=1+1") == "'=1+1"
    assert cell_value(Decimal("-1")) == Decimal("-1")


def test_custom_excel_sheet_with_preamble_is_read(tmp_path):
    openpyxl = pytest.importorskip("openpyxl")
    book = openpyxl.Workbook()
    sheet = book.active
    sheet.title = "História"
    sheet.append(["Výpis od brokera"])
    sheet.append([])
    sheet.append(["type", "time", "asset", "amount", "currency", "quantity", "isin", "symbol"])
    sheet.append(["buy", "2025-01-02 10:00:00", "stock", "100", "EUR", "2", "US0378331005", "AAPL"])
    sheet.append(["dividend", "2025-02-03", "stock", "1.5", "EUR", "", "US0378331005", "AAPL"])
    path = tmp_path / "custom.xlsx"
    book.save(path)
    statement = load(path)
    assert [event["kind"] for event in statement.events] == ["buy", "dividend"]
    assert statement.source_file == "custom.xlsx:história"
    assert statement.skipped == []
    assert statement.events[1]["amount"] == {"amount": "1.5", "currency": "EUR"}


def test_trading212_pdf_number_and_symbol_helpers():
    from taxmath_import import trading212_pdf as pdf

    assert pdf._euro_number("0,01") == Decimal("0.01")
    assert pdf._euro_number("24 310p") == Decimal("24310")
    assert pdf._amount("173,36$") == (Decimal("173.36"), "USD")
    assert pdf._amount("0,9224Fr") == (Decimal("0.9224"), "CHF")
    assert pdf._amount("1,212,345.67 Kč") == (Decimal("1212345.67"), "CZK")
    assert pdf._symbol_currency("2093p") == "GBX"


def test_trading212_pdf_cash_and_action_classification():
    from taxmath_import import trading212_pdf as pdf

    assert pdf._classify_action("Nákup") == "buy"
    assert pdf._classify_action("Predať") == "sell"
    assert pdf._classify_action("Buy") == "buy"
    assert pdf._classify_cash("Úrok v hotovosti Interest on cash") == "interest_cash"
    assert pdf._classify_cash("Úroková sadzba na úver Share lending interest") == "interest_lending"
    assert pdf._classify_cash("Akciové podiely zdarma Free Shares Promotion") == "free_shares"
    assert pdf._classify_cash("Vklad cez JP Morgan Bank Transfer") == "deposit"
    assert pdf._classify_cash("Nákup kartou") == "card"
    assert pdf._classify_cash("Poplatok za vklad prostredníctvom Adyen") == "fee"
    assert pdf._classify_cash("Záhadná operácia") == "other"


def test_trading212_pdf_country_names():
    from taxmath_import import trading212_pdf as pdf

    for name, code in [("Spojené štáty", "US"), ("Spojené kráľovstvo", "GB"),
                       ("Južná Kórea", "KR"), ("Španielsko", "ES"), ("Švajčiarsko", "CH")]:
        assert pdf.COUNTRY_CODES[pdf._compact(name)] == code


def test_agent_endpoint_and_document_reading(tmp_path):
    from run_agent import endpoint_url, read_document

    assert endpoint_url("http://localhost:8000/v1") == "http://localhost:8000/v1/chat/completions"
    assert endpoint_url("https://api.openai.com/v1/chat/completions") == (
        "https://api.openai.com/v1/chat/completions"
    )
    document = tmp_path / "poznamka.md"
    document.write_text("# Poznámka\nAhoj", encoding="utf-8")
    assert read_document(document) == "# Poznámka\nAhoj"


def test_agent_never_follows_redirects():
    from run_agent import NoRedirect

    assert NoRedirect().redirect_request(None, None, 302, "", {}, "https://example.com/") is None


@pytest.mark.parametrize(("raw", "expected"), [
    ("12,50", "12.50"), ("1234,5", "1234.5"), ("1.234,56", "1234.56"), ("1 234,56", "1234.56"),
    ("0,125", "0.125"), ("1,234", "1234"), ("1,234,567", "1234567"), ("-1,234.5", "-1234.5"),
])
def test_decimal_comma_is_not_dropped(raw, expected):
    assert parse_decimal(raw) == Decimal(expected)


@pytest.mark.parametrize("raw", ["1,23,456", "12,34.5", "1,2,3"])
def test_unclear_grouping_is_an_error(raw):
    with pytest.raises(ImportFailure):
        parse_decimal(raw)


CUSTOM = "type;time;asset;symbol;quantity;amount;currency\n"


def test_custom_csv_refuses_ambiguous_number(tmp_path):
    good = load(write(tmp_path, CUSTOM + "buy;2025-01-02;stock;A;1,5;12,50;EUR\n"))
    assert good.events[0]["quantity"] == "1.5" and good.events[0]["amount"]["amount"] == "12.5"
    bad = load(write(tmp_path, CUSTOM + "buy;2025-01-02;stock;A;1;1,234;EUR\n"))
    assert not bad.events and bad.skipped[0]["important"]


def test_bad_ibkr_row_does_not_lose_the_rest(tmp_path):
    content = (
        "Statement,Header,Field Name,Field Value\n"
        "Interest,Header,Currency,Date,Description,Amount\n"
        "Interest,Data,USD,2025-01-05,Good,5\n"
        "Interest,Data,USD,2025-01-05,Bad,abc\n"
        "Dividends,Header,Currency,Date,Description,Amount\n"
        "Dividends,Data,USD,not a date,X(US0000000001) Dividend,5\n"
    )
    statement = load(write(tmp_path, content))
    assert [event["name"] for event in statement.events] == ["Good"]
    assert len(statement.skipped) == 2 and all(row["important"] for row in statement.skipped)


def test_etoro_staking_is_reported_as_unresolved():
    from taxmath_import import etoro

    sheets = {
        "closed positions": [("Position ID",)],
        "account activity": [("Date", "Type", "Amount"), ("01/02/2025 10:00:00", "Staking", 5)],
    }
    assert etoro.load(Path("x.xlsx"), sheets).skipped[0]["important"]


def test_messages_follow_the_app_language(tmp_path, monkeypatch):
    path = write(tmp_path, "")
    monkeypatch.setenv("TAXMATH_LANG", "en")
    with pytest.raises(ImportFailure, match="the file is empty"):
        load(path)
    monkeypatch.setenv("TAXMATH_LANG", "sk")
    with pytest.raises(ImportFailure, match="prázdny"):
        load(path)


def test_language_does_not_change_event_ids(tmp_path, monkeypatch):
    ids = []
    for language in ("sk", "en"):
        monkeypatch.setenv("TAXMATH_LANG", language)
        ids.append([event["id"] for event in load(SAMPLES / "DEMO-xtb.xlsx").events])
    assert ids[0] == ids[1]


def test_xml_bomb_in_workbook_is_refused(tmp_path):
    import zipfile

    path = tmp_path / "bomb.xlsx"
    bomb = '<?xml version="1.0"?><!DOCTYPE x [<!ENTITY a "aaaa">]><x>&a;</x>'
    with zipfile.ZipFile(SAMPLES / "DEMO-xtb.xlsx") as source, zipfile.ZipFile(path, "w") as target:
        for item in source.namelist():
            target.writestr(item, bomb if item == "xl/workbook.xml" else source.read(item))
    with pytest.raises(ImportFailure):
        load(path)


REVOLUT = """USD Profit and Loss Statement Sells Summary
Revolut Securities Europe UAB
Other Transactions US$0
Sells
Date acquired Date sold Symbol Security name ISIN Country Quantity Cost basis Gross proceeds Gross PnL Fees
2025-01-02 2025-03-04 AAPL Apple US0378331005 US 1.5 US$1,300 US$1,350.50 US$50.50 US$2.10
€1,250 €1,290 €40 €2
Rate: 0.96 Rate: 0.95
2025-01-02 2025-03-04 VUSA Vanguard S&P 500 UCITS ETF (Dist) IE00B3XXRP09 IE 2 US$20 US$15 -US$5 US$0
Total US$1,320 US$1,365.50 US$45.50 US$2.10
USD Profit and Loss Statement
Other income & fees
2025-05-15 AAPL Apple dividend US0378331005 US US$10 US$1.50 US$8.50
2025-05-16 840400 Allianz dividend DE0008404005 DE US$2 - US$2
Total US$12 US$1.50 US$10.50
Glossary
Unprocessed Positions
"""


def revolut(content):
    from taxmath_import import revolut as reader

    assert reader.matches(content)
    return reader.load(Path("revolut.pdf"), content)


def test_revolut_sales_and_dividends():
    statement = revolut(REVOLUT)
    assert statement.skipped == []
    apple, fund, dividend, untaxed = statement.events
    assert (apple["opened"], apple["time"]) == ("2025-01-02T00:00:00", "2025-03-04T00:00:00")
    assert (apple["cost"], apple["proceeds"]) == (
        {"amount": "1300", "currency": "USD"}, {"amount": "1350.5", "currency": "USD"})
    assert apple["fees"] == [{"amount": "2.1", "currency": "USD"}]
    assert (fund["asset"], fund["fees"]) == ("etf", [])
    assert (dividend["name"], dividend["amount"]["amount"], dividend["tax_withheld"]["amount"]) == ("Apple", "10", "1.5")
    assert (untaxed["country"], untaxed["tax_withheld"]) == ("DE", None)


@pytest.mark.parametrize(("old", "new"), [
    ("US$50.50 US$2.10", "US$90 US$2.10"),  # zisk nesedí s výnosom
    ("Total US$1,320", "Total US$1,400"),  # súčet nesedí s riadkami
    ("Total US$12 US$1.50 US$10.50\n", ""),
    ("Apple dividend", "Apple custody fee"),
    ("Other Transactions US$0", "Other Transactions US$7"),
    ("Sells\n", "Unprocessed Positions\n"),
    ("US$20 US$15 -US$5", "€20 €15 -€5"),  # cudzia mena v tabuľke
])
def test_revolut_reports_what_does_not_fit(old, new):
    assert old in REVOLUT
    assert any(item["important"] for item in revolut(REVOLUT.replace(old, new, 1)).skipped)


def test_revolut_account_statement_is_refused_with_advice():
    with pytest.raises(ImportFailure, match="Profit and Loss"):
        revolut("Account Statement\nRevolut Securities Europe UAB\nUSD Transactions")
