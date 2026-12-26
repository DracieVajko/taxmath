"""XTB: export histórie z xStation (.xlsx), uzavreté pozície a hotovostné operácie."""

from __future__ import annotations

import re
from pathlib import Path
from typing import Any

from .common import (
    Columns, ImportFailure, Statement, money, optional_decimal, parse_decimal, parse_time, say, text,
)

# Prípona symbolu je burza, nie sídlo emitenta. Slúži iba ako predvolený odhad.
SUFFIX_COUNTRY = {
    "US": "US", "DE": "DE", "FR": "FR", "UK": "GB", "PL": "PL", "CZ": "CZ", "ES": "ES",
    "IT": "IT", "NL": "NL", "PT": "PT", "BE": "BE", "CH": "CH", "FI": "FI", "SE": "SE",
    "DK": "DK", "NO": "NO",
}
IGNORED = ("deposit", "withdrawal", "transfer", "purchase", "sale", "close trade", "profit",
           "swap", "commission", "rollover", "conversion", "subaccount")


def matches(sheets: dict[str, Any]) -> bool:
    return any(re.search(r"(closed position|cash operation)", name) for name in sheets)


def load(path: Path, sheets: dict[str, list[tuple[Any, ...]]]) -> Statement:
    statement = Statement("XTB", path.name)
    currency = _account_currency(path, sheets)
    found = set()
    for name, rows in sheets.items():
        if "closed position" in name:
            found.add("closed")
            _closed_sheet(statement, rows, currency)
        elif "cash operation" in name:
            found.add("cash")
            _cash_sheet(statement, rows, currency)
    if "closed" not in found:
        statement.warn(say(
            "Chýba hárok uzavretých pozícií, predaje sa nenačítali",
            "The closed positions sheet is missing, sales were not loaded"))
    if "cash" not in found:
        statement.warn(say(
            "Chýba hárok hotovostných operácií, dividendy a úroky sa nenačítali",
            "The cash operations sheet is missing, dividends and interest were not loaded"))
    statement.warn(say(
        "XTB neuvádza ISIN: v Nástrojoch označ ETF a skontroluj štát pri dividendách",
        "XTB gives no ISIN: mark ETFs in Instruments and check the dividend country"))
    return statement


def _account_currency(path: Path, sheets: dict[str, list[tuple[Any, ...]]]) -> str:
    for rows in sheets.values():
        for above, below in zip(rows[:15], rows[1:16]):
            for position, cell in enumerate(above):
                if text(cell).lower() == "currency":
                    value = text(below[position]) if position < len(below) else ""
                    if re.fullmatch(r"[A-Z]{3}", value):
                        return value
    named = re.search(r"(?<![A-Z])(EUR|USD|CZK|PLN|GBP|HUF|RON)(?![A-Z])", path.stem)
    if named:
        return named.group(1)
    raise ImportFailure(say(
        "vo výpise XTB sa nenašla mena účtu", "the XTB statement does not show the account currency"))


def _table(rows: list[tuple[Any, ...]], *required: str) -> tuple[Columns, int]:
    for position, row in enumerate(rows):
        columns = Columns(row)
        if all(columns.has(name) for name in required):
            return columns, position + 1
    raise ImportFailure(say(
        f"nenašla sa tabuľka so stĺpcami {', '.join(required)}",
        f"no table with the columns {', '.join(required)} was found"))


def _closed_sheet(statement: Statement, rows: list[tuple[Any, ...]], currency: str) -> None:
    columns, start = _table(rows, "Symbol", "Open time", "Close time")
    for number, row in enumerate(rows[start:], start=start + 1):
        symbol = text(columns.get(row, "Symbol"))
        if not symbol or not text(columns.get(row, "Close time")):
            continue  # prázdny riadok alebo súčet
        try:
            _closed_row(statement, columns, row, symbol, currency)
        except ImportFailure as error:
            statement.skip(number, say(
                f"uzavreté pozície: {error}", f"closed positions: {error}"), important=True)


def _closed_row(
    statement: Statement, columns: Columns, row: tuple[Any, ...], symbol: str, currency: str
) -> None:
    opened, closed = (parse_time(columns.get(row, c)) for c in ("Open time", "Close time"))
    volume = parse_decimal(columns.require(row, "Volume"))
    cost_of = {c: -optional_decimal(columns.get(row, c)) for c in ("Commission", "Swap", "Rollover")}
    fees = [money(value, currency) for value in cost_of.values() if value]
    # Jedna pozícia sa môže zatvárať po častiach, preto je v ID aj čas a objem.
    position = text(columns.get(row, "Position", "Position ID"))
    event_id = f"{position}-{closed:%Y%m%d%H%M%S}-{volume.normalize():f}" if position else ""
    common = {"symbol": symbol, "name": symbol, "fees": fees, "event_id": event_id}

    on_margin = optional_decimal(columns.require(row, "Margin")) != 0
    short = text(columns.get(row, "Type")).lower().startswith("sell")
    if on_margin or short:
        result = parse_decimal(columns.require(row, "Gross P/L", "Gross Profit"))
        statement.add("derivative_result", closed, result=money(result, currency), **common)
        return
    statement.add(
        "closed_position", closed, asset="stock", quantity=str(volume),
        opened=opened.isoformat(timespec="seconds"),
        cost=money(parse_decimal(columns.require(row, "Purchase value")), currency),
        proceeds=money(parse_decimal(columns.require(row, "Sale value")), currency),
        **common,
    )


def _cash_sheet(statement: Statement, rows: list[tuple[Any, ...]], currency: str) -> None:
    columns, start = _table(rows, "Type", "Time", "Amount")
    dividends: dict[tuple[str, Any], list[Any]] = {}
    for number, row in enumerate(rows[start:], start=start + 1):
        kind = text(columns.get(row, "Type")).lower()
        if not kind or not text(columns.get(row, "Time")):
            continue
        try:
            time = parse_time(columns.get(row, "Time"))
            amount = parse_decimal(columns.get(row, "Amount"))
            symbol = text(columns.get(row, "Symbol", "Ticker", "Instrument"))
            entry_id = text(columns.get(row, "ID"))
            if kind.startswith(("divident", "dividend")):
                entry = dividends.setdefault((symbol, time.date()), [time, entry_id, 0, 0])
                entry[2] += amount
            elif "withholding tax" in kind:
                entry = dividends.setdefault((symbol, time.date()), [time, entry_id, 0, 0])
                entry[3] -= amount
            elif "interest" in kind and "tax" in kind:
                statement.skip(number, say(
                    f"daň z úroku {amount} {currency} over ručne",
                    f"check the interest tax {amount} {currency} manually"), important=True)
            elif "interest" in kind:
                statement.add("interest", time, event_id=entry_id, name="Úrok XTB",
                              amount=money(amount, currency))
            elif not any(word in kind for word in IGNORED):
                statement.skip(number, say(
                    f"neznáma operácia {kind!r} {amount} {currency}",
                    f"unknown operation {kind!r} {amount} {currency}"), important=True)
        except ImportFailure as error:
            statement.skip(number, say(
                f"hotovostné operácie: {error}", f"cash operations: {error}"), important=True)
    for (symbol, _), (time, entry_id, gross, tax) in dividends.items():
        statement.add(
            "dividend", time, event_id=f"div-{entry_id}" if entry_id else "", asset="stock",
            symbol=symbol, name=symbol, country=SUFFIX_COUNTRY.get(symbol.rpartition(".")[2], ""),
            amount=money(parse_decimal(gross), currency), net_of_tax=False,
            tax_withheld=money(parse_decimal(tax), currency) if tax else None,
        )
