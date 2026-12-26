"""Trading 212: CSV export histórie (Invest) a CSV export CFD účtu."""

from __future__ import annotations

import re
from decimal import Decimal
from pathlib import Path

from .common import (
    Columns, ImportFailure, Statement, classify, money, optional_decimal, parse_decimal,
    parse_time, read_csv, say, text,
)

FEE_COLUMN = re.compile(r"(fee|stamp duty|transaction tax|levy)", re.IGNORECASE)
CASH_MOVES = (
    "deposit", "withdrawal", "currency conversion", "card debit", "card credit",
    "spending cashback", "new card cost", "transfer in", "transfer out",
)


def matches(header: list[str]) -> bool:
    return header[:1] == ["Action"] and "Time" in header


def matches_cfd(header: list[str]) -> bool:
    columns = Columns(header)
    return columns.has("Total result") and columns.has("Result")


def load(path: Path) -> Statement:
    rows = read_csv(path)
    header, columns = rows[0], Columns(rows[0])
    statement = Statement("Trading 212", path.name)
    fee_columns = [
        name for name in header
        if FEE_COLUMN.search(name) and not name.lower().startswith(("currency (", "withholding"))
    ]
    for number, row in enumerate(rows[1:], start=2):
        if any(row):
            try:
                _load_row(statement, columns, fee_columns, row, number)
            except ImportFailure as error:
                statement.skip(number, str(error), important=True)
    return statement


def _total(columns: Columns, row: list[str]) -> tuple[Decimal, str]:
    if columns.has("Currency (Total)"):
        return parse_decimal(columns.get(row, "Total")), text(columns.get(row, "Currency (Total)"))
    for currency in ("EUR", "USD", "GBP", "CZK", "PLN", "CHF"):
        if columns.has(f"Total ({currency})"):
            return parse_decimal(columns.get(row, f"Total ({currency})")), currency
    raise ImportFailure(say(
        "vo výpise chýba stĺpec 'Total'", "the statement has no column 'Total'"))


def _fees(columns: Columns, fee_columns: list[str], row: list[str], account: str) -> Decimal:
    """Súčet poplatkov v mene účtu. Total ich už obsahuje."""
    total = Decimal(0)
    for name in fee_columns:
        base = re.sub(r"\s*\([A-Z]{3}\)$", "", name)
        suffix = re.search(r"\(([A-Z]{3})\)$", name)
        currency = suffix.group(1) if suffix else text(columns.get(row, f"Currency ({base})"))
        if currency == account:
            total += abs(optional_decimal(columns.get(row, name)))
    return total


def _load_row(
    statement: Statement, columns: Columns, fee_columns: list[str], row: list[str], number: int
) -> None:
    action = text(columns.get(row, "Action")).lower()
    if action.startswith(CASH_MOVES):
        return
    time = parse_time(columns.require(row, "Time"))
    isin, name = text(columns.get(row, "ISIN")), text(columns.get(row, "Name"))
    common = {"symbol": text(columns.get(row, "Ticker")), "isin": isin, "name": name}

    if action.endswith((" buy", " sell")):
        total, account = _total(columns, row)
        total = abs(total)
        fees = _fees(columns, fee_columns, row, account)
        buying = action.endswith(" buy")
        asset = classify(isin, name)
        if not isin:
            asset = "crypto"
            statement.warn(say(
                "Obchody bez ISIN sú zaradené ako krypto, skontroluj ich v Nástrojoch",
                "Trades without an ISIN are treated as crypto, check them in Instruments"))
        statement.add(
            "buy" if buying else "sell", time,
            event_id=text(columns.get(row, "ID")), asset=asset,
            quantity=str(parse_decimal(columns.require(row, "No. of shares"))),
            amount=money(total - fees if buying else total + fees, account),
            fees=[money(fees, account)] if fees else [], **common,
        )
    elif action.startswith("dividend"):
        if "return of capital" in action:
            statement.skip(number, say(
                f"{name}: vrátenie kapitálu posúď ručne",
                f"{name}: assess the return of capital manually"), important=True)
            return
        total, account = _total(columns, row)
        tax = optional_decimal(columns.get(row, "Withholding tax"))
        tax_currency = text(columns.get(row, "Currency (Withholding tax)")) or account
        statement.add(
            "dividend", time, event_id=text(columns.get(row, "ID")),
            asset=classify(isin, name), amount=money(total, account), net_of_tax=True,
            tax_withheld=money(abs(tax), tax_currency) if tax else None, **common,
        )
    elif "interest" in action:
        total, account = _total(columns, row)
        common["name"] = name or text(columns.get(row, "Action"))
        statement.add(
            "interest", time, event_id=text(columns.get(row, "ID")),
            amount=money(total, account), **common,
        )
    elif "split" in action:
        statement.skip(
            number, say(
                f"{name}: delenie akcií pridaj cez vlastné CSV (type=split)",
                f"{name}: add the stock split through a custom CSV (type=split)"), important=True
        )
    else:
        statement.skip(number, say(
            f"neznáma operácia {action!r}", f"unknown operation {action!r}"), important=True)


def load_cfd(path: Path) -> Statement:
    rows = read_csv(path)
    columns = Columns(rows[0])
    statement = Statement("Trading 212 CFD", path.name)
    statement.warn(say(
        "Formát CFD exportu nie je overený na skutočnom výpise, porovnaj súčet",
        "The CFD export format was not verified on a real statement, compare the total"))
    for number, row in enumerate(rows[1:], start=2):
        if not any(row):
            continue
        try:
            currency = text(columns.require(
                row, "Currency (Total result)", "Account currency", "Currency (Result)"))
            statement.add(
                "derivative_result",
                parse_time(columns.require(row, "Close time", "Time closed", "Time")),
                event_id=text(columns.get(row, "ID", "Position ID", "Order ID")),
                symbol=text(columns.get(row, "Ticker", "Instrument")),
                name=text(columns.get(row, "Name", "Instrument")),
                result=money(parse_decimal(columns.get(row, "Total result")), currency),
            )
        except ImportFailure as error:
            statement.skip(number, str(error), important=True)
    return statement
