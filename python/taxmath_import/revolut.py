"""Revolut: PDF výkaz ziskov a strát (Profit and Loss Statement).

Obsahuje predaje už spárované s nákupmi, ISIN, poplatky a hrubé dividendy so zrazenou daňou.
Výpis obchodov (Account Statement) tieto údaje nemá, preto sa odmietne s vysvetlením.
Riadky aj súčty sa kontrolujú; čo nesedí, skončí v `skipped`.
"""

from __future__ import annotations

import re
from decimal import Decimal
from pathlib import Path

import pypdfium2 as pdfium

from .common import ImportFailure, Statement, check_size, classify, money, parse_decimal, parse_time, say
from .trading212_pdf import page_rows

BROKER = "Revolut"
CURRENCIES = {"US$": "USD", "€": "EUR", "£": "GBP"}

DAY = r"\d{4}-\d{2}-\d{2}"
SUM = r"(-?[^\s\d-]{0,4}\d[\d,]*(?:\.\d+)?)"
PAPER = r"(\S+) (.+) ([A-Z]{2}[A-Z0-9]{9}\d) ([A-Z]{2}) "
SALE = re.compile(rf"({DAY}) ({DAY}) {PAPER}([\d,.]+) {SUM} {SUM} {SUM} {SUM}")
INCOME = re.compile(rf"({DAY}) {PAPER}{SUM} (?:-|{SUM}) {SUM}")
SECTION = re.compile(r"^([A-Z]{3}) Profit and Loss Statement", re.M)
ROW = re.compile(rf"^{DAY} .*", re.M)
TOTAL = re.compile(r"^Total (.*\d.*)", re.M)
COLUMN_GAP = 4
CENT = Decimal("0.01")


def read_text(path: Path) -> str:
    """Text po riadkoch podľa polohy na strane; poradie textu v súbore je iné."""
    check_size(path)
    try:
        document = pdfium.PdfDocument(path)
    except pdfium.PdfiumError as error:
        raise ImportFailure(say("PDF je poškodené alebo chránené heslom", "the PDF is damaged or has a password")) from error
    try:
        return "\n".join(_line(cells) for page in document for _, cells in page_rows(page))
    finally:
        document.close()


def _line(cells: list[tuple[float, float, str]]) -> str:
    """Slová delia medzery z PDF, stĺpce iba vzdialenosť."""
    line, end = "", None
    for left, right, char in cells:
        if end is not None and left - end > COLUMN_GAP:
            line += " "
        line, end = line + char, right
    return " ".join(line.split())


def matches(text: str) -> bool:
    return "Revolut" in text and ("Profit and Loss Statement" in text or "Account Statement" in text)


def load(path: Path, text: str) -> Statement:
    if "Profit and Loss Statement" not in text:
        raise ImportFailure(say(
            "toto je výpis obchodov Revolut; na daň treba výkaz „Profit and Loss“ (zisky a straty), "
            "ktorý si stiahneš v tej istej časti aplikácie Revolut",
            "this is the Revolut account statement; the tax needs the Profit and Loss statement, "
            "which is in the same place in the Revolut app"))
    statement = Statement(BROKER, path.name)
    parts = SECTION.split(text)
    if len(parts) < 3:
        raise ImportFailure(say("vo výkaze Revolut nie je žiadna mena", "the Revolut statement has no currency"))
    for currency, body in zip(parts[1::2], parts[2::2]):
        _section(statement, currency, body.split("\nGlossary")[0])
    if "does not account for any fees" in text:
        statement.warn(say(
            "Výkaz robo poradcu neobsahuje jeho poplatky, daň je počítaná bez nich",
            "The robo-advisor statement does not include its fees, the tax is calculated without them"))
    return statement


def _section(statement: Statement, currency: str, body: str) -> None:
    other = re.search(rf"^Other Transactions {SUM}", body, re.M)
    if other and _amount(other[1], currency):
        _problem(statement, f"Other Transactions {other[1]}")
    if "Unprocessed Positions" in body:
        _problem(statement, "Unprocessed Positions")
    sales: list[tuple[Decimal, ...]] = []
    incomes: list[tuple[Decimal, ...]] = []
    for number, chunk in enumerate(ROW.findall(body), start=1):
        try:
            if match := SALE.fullmatch(chunk):
                sales.append(_sale(statement, match, currency))
            elif match := INCOME.fullmatch(chunk):
                incomes.append(_income(statement, match, currency))
            else:
                raise ImportFailure(say("neznámy riadok", "unknown row"))
        except ImportFailure as error:
            statement.skip(number, f"{currency}: {error}: {chunk[:120]}", important=True)
    _check_totals(statement, currency, body, sales, incomes)


def _amount(raw: str, currency: str) -> Decimal:
    symbol = re.sub(r"[\d.,-]", "", raw)
    if CURRENCIES.get(symbol, currency) != currency:
        raise ImportFailure(say(f"suma {raw} nie je v {currency}", f"the amount {raw} is not in {currency}"))
    return parse_decimal(raw.replace(symbol, "").replace(",", ""))


def _sale(statement: Statement, row: re.Match[str], currency: str) -> tuple[Decimal, ...]:
    opened, closed, symbol, name, isin, _, quantity = row.groups()[:7]
    cost, proceeds, profit, fees = (_amount(row[index], currency) for index in (8, 9, 10, 11))
    # Každá suma je zaokrúhlená zvlášť, rozdiel môže byť dva centy.
    if abs(proceeds - cost - profit) > 2 * CENT:
        raise ImportFailure(say("výnos mínus náklady nie je zisk", "proceeds minus cost is not the profit"))
    statement.add(
        "closed_position", parse_time(closed), asset=classify(isin, name), symbol=symbol, isin=isin, name=name,
        quantity=str(parse_decimal(quantity.replace(",", ""))), opened=parse_time(opened).isoformat(),
        cost=money(cost, currency), proceeds=money(proceeds, currency),
        fees=[money(fees, currency)] if fees else [],
    )
    return cost, proceeds, profit, fees


def _income(statement: Statement, row: re.Match[str], currency: str) -> tuple[Decimal, ...]:
    day, symbol, name, isin, country = row.groups()[:5]
    gross, net = _amount(row[6], currency), _amount(row[8], currency)
    tax = _amount(row[7], currency) if row[7] else Decimal(0)
    if not name.lower().endswith("dividend"):
        raise ImportFailure(say("neznámy druh príjmu", "unknown kind of income"))
    if abs(gross - tax - net) > 2 * CENT:
        raise ImportFailure(say("hrubá suma mínus daň nie je čistá", "gross minus tax is not the net amount"))
    name = name[: -len("dividend")].strip()
    statement.add(
        "dividend", parse_time(day), asset=classify(isin, name), symbol=symbol, isin=isin, name=name,
        country=country, amount=money(gross, currency), net_of_tax=False,
        tax_withheld=money(tax, currency) if tax else None,
    )
    return gross, tax, net


def _check_totals(statement: Statement, currency: str, body: str, *tables: list[tuple[Decimal, ...]]) -> None:
    """Riadky sú zaokrúhlené na centy, súčet Revolutu je z presných čísel."""
    totals = [
        [Decimal(0) if raw == "-" else _amount(raw, currency) for raw in found[1].split()]
        for found in TOTAL.finditer(body)
    ]
    filled = [rows for rows in tables if rows]
    if len(totals) != len(filled):
        _problem(statement, say(f"{currency}: chýba súčet tabuľky", f"{currency}: the total of a table is missing"))
        return
    for rows, total in zip(filled, totals):
        sums = [sum(column, Decimal(0)) for column in zip(*rows)]
        limit = CENT / 2 * len(rows) + CENT
        if len(sums) != len(total) or any(abs(a - b) > limit for a, b in zip(sums, total)):
            _problem(statement, say(
                f"{currency}: riadky nesedia so súčtom Revolutu {' '.join(map(str, total))}",
                f"{currency}: the rows do not match the Revolut total {' '.join(map(str, total))}"))


def _problem(statement: Statement, reason: str) -> None:
    statement.skip(0, reason, important=True)
