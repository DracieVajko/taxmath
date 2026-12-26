"""Interactive Brokers: Activity Statement v CSV (anglická verzia)."""

from __future__ import annotations

import re
from decimal import Decimal
from pathlib import Path
from typing import Any

from .common import (
    ISIN_PATTERN, Columns, ImportFailure, Statement, classify, money, optional_decimal,
    parse_decimal, parse_time, read_csv, say, text,
)

SPOT = {"Stocks": "stock", "Crypto": "crypto", "Bonds": "bond"}
REALIZED = ("CFDs", "Futures")


def matches(rows: list[list[str]]) -> bool:
    return any(row[:2] == ["Statement", "Header"] for row in rows[:5])


def load(path: Path) -> Statement:
    statement = Statement("Interactive Brokers", path.name)
    sections: dict[str, list[tuple[int, Columns, list[str]]]] = {}
    columns = None
    for number, row in enumerate(read_csv(path), start=1):
        if len(row) < 3:
            continue
        if row[1] == "Header":
            columns = Columns(row)
        elif row[1] == "Data" and columns is not None:
            sections.setdefault(row[0], []).append((number, columns, row))

    instruments: dict[str, tuple[str, str, str]] = {}
    for _, cols, row in sections.get("Financial Instrument Information", []):
        kind = text(cols.get(row, "Type")).upper()
        for symbol in text(cols.get(row, "Symbol")).split(","):
            isin = ISIN_PATTERN.search(text(cols.get(row, "Security ID")))
            instruments[symbol.strip()] = (
                isin.group(0) if isin else "", text(cols.get(row, "Description")), kind)

    for number, cols, row in sections.get("Trades", []):
        try:
            _trade(statement, instruments, number, cols, row)
        except ImportFailure as error:
            statement.skip(number, f"Trades: {error}", important=True)
    _dividends(statement, instruments, sections)
    for number, cols, row in sections.get("Interest", []):
        if text(cols.get(row, "Currency")).startswith("Total"):
            continue
        try:
            amount = parse_decimal(cols.get(row, "Amount"))
            if amount > 0:
                statement.add("interest", parse_time(cols.get(row, "Date")),
                              name=text(cols.get(row, "Description")),
                              amount=money(amount, text(cols.get(row, "Currency"))))
        except ImportFailure as error:
            statement.skip(number, f"Interest: {error}", important=True)
    for number, cols, row in sections.get("Corporate Actions", []):
        description = text(cols.get(row, "Description"))
        if description:
            statement.skip(number, say(
                f"korporátna udalosť, posúď ručne: {description}",
                f"corporate action, assess manually: {description}"), important=True)
    return statement


def _trade(statement: Statement, instruments: dict[str, tuple[str, str, str]], number: int,
           cols: Columns, row: list[str]) -> None:
    if text(cols.get(row, "DataDiscriminator")) != "Order":
        return
    category, symbol = text(cols.get(row, "Asset Category")), text(cols.get(row, "Symbol"))
    if category == "Forex":
        return
    currency, time = text(cols.get(row, "Currency")), parse_time(cols.get(row, "Date/Time"))
    isin, name, kind = instruments.get(symbol, ("", symbol, ""))
    common = {"symbol": symbol, "isin": isin, "name": name}
    if category in REALIZED:
        # Realized P/L už obsahuje poplatky.
        result = optional_decimal(cols.get(row, "Realized P/L"))
        if result:
            statement.add("derivative_result", time, result=money(result, currency), **common)
        return
    if category not in SPOT:
        statement.skip(number, say(
            f"{symbol}: {category} zatiaľ nie je podporené",
            f"{symbol}: {category} is not supported yet"), important=True)
        return
    asset = SPOT[category]
    if asset == "stock":
        asset = "etf" if kind == "ETF" else classify(isin, name)
    quantity = parse_decimal(cols.get(row, "Quantity"))
    fee = -optional_decimal(cols.get(row, "Comm/Fee", "Comm in EUR"))
    statement.add(
        "buy" if quantity > 0 else "sell", time, asset=asset, quantity=str(abs(quantity)),
        amount=money(abs(parse_decimal(cols.get(row, "Proceeds"))), currency),
        fees=[money(fee, currency)] if fee else [], **common,
    )


def _dividends(statement: Statement, instruments: dict[str, tuple[str, str, str]],
               sections: dict[str, Any]) -> None:
    merged: dict[tuple[str, str, str], dict[str, Any]] = {}
    for section in ("Dividends", "Withholding Tax"):
        for number, cols, row in sections.get(section, []):
            currency = text(cols.get(row, "Currency"))
            if currency.startswith("Total"):
                continue
            description = text(cols.get(row, "Description"))
            try:
                amount = parse_decimal(cols.get(row, "Amount"))
                parse_time(cols.get(row, "Date"))
            except ImportFailure as error:
                statement.skip(number, f"{section}: {error}", important=True)
                continue
            isin = ISIN_PATTERN.search(description)
            if not isin:
                statement.skip(number, say(
                    f"{section}: bez ISIN, posúď ručne: {description}",
                    f"{section}: no ISIN, assess manually: {description}"), important=True)
                continue
            key = (isin.group(0), text(cols.get(row, "Date")), currency)
            entry = merged.setdefault(
                key, {"gross": Decimal(0), "tax": Decimal(0), "country": "",
                      "symbol": description.split("(")[0].strip()})
            entry["gross" if section == "Dividends" else "tax"] += amount
            taxed_in = re.search(r"- ([A-Z]{2}) Tax", description)
            if taxed_in:
                entry["country"] = taxed_in.group(1)
    for (isin, day, currency), entry in merged.items():
        _, name, kind = instruments.get(entry["symbol"], ("", entry["symbol"], ""))
        statement.add(
            "dividend", parse_time(day), symbol=entry["symbol"], isin=isin, name=name,
            country=entry["country"], asset="etf" if kind == "ETF" else classify(isin, name),
            amount=money(entry["gross"], currency), net_of_tax=False,
            tax_withheld=money(-entry["tax"], currency) if entry["tax"] else None,
        )
