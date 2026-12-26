"""eToro: Account Statement (.xlsx). Sumy sú v USD."""

from __future__ import annotations

from pathlib import Path
from typing import Any

from .common import (
    Columns, ImportFailure, Statement, money, optional_decimal, parse_decimal, parse_time, say, text,
)

ASSETS = {"stocks": "stock", "stock": "stock", "etf": "etf", "etfs": "etf",
          "crypto": "crypto", "cryptocurrencies": "crypto"}


def matches(sheets: dict[str, Any]) -> bool:
    return "closed positions" in sheets and "account activity" in sheets


def load(path: Path, sheets: dict[str, list[tuple[Any, ...]]]) -> Statement:
    statement = Statement("eToro", path.name)
    for name, handler in (
        ("closed positions", _closed), ("dividends", _dividend), ("account activity", _activity),
    ):
        rows = sheets.get(name, [])
        if not rows:
            continue
        columns = Columns(rows[0])
        for number, row in enumerate(rows[1:], start=2):
            if any(value is not None for value in row):
                try:
                    handler(statement, columns, row)
                except ImportFailure as error:
                    statement.skip(number, f"{name}: {error}", important=True)
    if "dividends" not in sheets:
        statement.warn(say(
            "Výpis nemá hárok Dividends, dividendy sa nenačítali",
            "The statement has no Dividends sheet, dividends were not loaded"))
    return statement


def _closed(statement: Statement, columns: Columns, row: tuple[Any, ...]) -> None:
    position = text(columns.require(row, "Position ID"))
    kind = text(columns.require(row, "Type")).lower()
    name = text(columns.get(row, "Action", "Instrument"))
    for prefix in ("Buy ", "Sell "):
        name = name.removeprefix(prefix)
    direction = text(columns.get(row, "Long / Short", "Action")).lower()
    leverage = optional_decimal(text(columns.get(row, "Leverage")).lower().removeprefix("x"))
    opened, closed = (parse_time(columns.require(row, c)) for c in ("Open Date", "Close Date"))
    profit = parse_decimal(columns.require(row, "Profit(USD)", "Profit"))
    common = {"symbol": name, "isin": text(columns.get(row, "ISIN")), "name": name}

    if kind == "cfd" or leverage > 1 or direction.startswith(("short", "sell")):
        overnight = optional_decimal(
            columns.get(row, "Overnight Fees and Dividends", "Rollover Fees and Dividends"))
        statement.add(
            "derivative_result", closed, event_id=position, result=money(profit, "USD"),
            fees=[money(-overnight, "USD")] if overnight else [], **common,
        )
        return
    if kind not in ASSETS:
        raise ImportFailure(say(
            f"pozícia {position}: neznámy druh {kind!r}", f"position {position}: unknown type {kind!r}"))
    amount = parse_decimal(columns.require(row, "Amount"))
    statement.add(
        "closed_position", closed, event_id=position, asset=ASSETS[kind],
        quantity=str(parse_decimal(columns.require(row, "Units"))),
        opened=opened.isoformat(timespec="seconds"),
        cost=money(amount, "USD"), proceeds=money(amount + profit, "USD"), **common,
    )


def _dividend(statement: Statement, columns: Columns, row: tuple[Any, ...]) -> None:
    kind = text(columns.get(row, "Type")).lower()
    if kind == "cfd":
        return  # Je už v poplatkoch a dividendách uzavretej CFD pozície.
    name = text(columns.get(row, "Instrument Name"))
    tax = abs(optional_decimal(columns.get(row, "Withholding Tax Amount (USD)")))
    statement.add(
        "dividend", parse_time(columns.require(row, "Date of Payment")),
        asset=ASSETS.get(kind, "stock"), symbol=name, name=name,
        isin=text(columns.get(row, "ISIN")),
        amount=money(parse_decimal(columns.require(row, "Net Dividend Received (USD)")), "USD"),
        net_of_tax=True, tax_withheld=money(tax, "USD") if tax else None,
    )


def _activity(statement: Statement, columns: Columns, row: tuple[Any, ...]) -> None:
    kind = text(columns.get(row, "Type"))
    lowered = kind.lower()
    if "interest" in lowered:
        statement.add(
            "interest", parse_time(columns.require(row, "Date")),
            amount=money(parse_decimal(columns.require(row, "Amount")), "USD"),
            name=kind,
        )
    elif "staking" in lowered or "airdrop" in lowered:
        raise ImportFailure(say(
            f"{kind}: staking alebo airdrop kryptoaktív posúď ručne",
            f"{kind}: assess crypto staking or airdrop manually"))
