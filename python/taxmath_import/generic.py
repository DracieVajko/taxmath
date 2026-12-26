"""Vlastné CSV pre brokerov a burzy bez priameho importu. Popis je v docs/VLASTNE-CSV.md."""

from __future__ import annotations

import re
from decimal import Decimal
from pathlib import Path
from typing import Any

from .common import (
    Columns, ImportFailure, Statement, money, parse_decimal, parse_time,
    read_csv, say, text,
)

ASSETS = {"stock", "etf", "etc", "bond", "crypto", "derivative"}


def matches(header: list[str]) -> bool:
    columns = Columns(header)
    return all(columns.has(name) for name in ("type", "time", "asset", "amount", "currency"))


def load(path: Path) -> Statement:
    rows = read_csv(path)
    return load_rows(path, rows, start=0, source=path.name)


def find_table(rows: list[tuple[Any, ...]]) -> int | None:
    """Prvý riadok, ktorý má hlavičku vlastného CSV (aj po úvodných riadkoch)."""
    for position, row in enumerate(rows[:50]):
        if matches([text(cell) for cell in row]):
            return position
    return None


def load_rows(
    path: Path, rows: list[tuple[Any, ...]], *, start: int, source: str
) -> Statement:
    columns = Columns(rows[start])
    broker = next(
        (text(columns.get(r, "broker")) for r in rows[start + 1:] if text(columns.get(r, "broker"))),
        "Vlastné CSV",
    )
    statement = Statement(broker, source)
    for number, row in enumerate(rows[start + 1:], start=start + 2):
        if any(text(cell) for cell in row):
            try:
                _load_row(statement, columns, row, broker)
            except ImportFailure as error:
                statement.skip(number, str(error), important=True)
    return statement


def _exact(value: str) -> Decimal:
    """Vlastné CSV píše človek: „1,234“ môže byť tisíc aj jedna celá, preto sa neháda."""
    if re.fullmatch(r"-?[1-9]\d{0,2},\d{3}", value.strip()):
        raise ImportFailure(say(
            f"nejednoznačné číslo {value!r}, použi desatinnú bodku",
            f"ambiguous number {value!r}, use a decimal point"))
    return parse_decimal(value)


def _optional(value: str) -> Decimal:
    return Decimal(0) if value in ("", "-", "--") else _exact(value)


def _load_row(statement: Statement, columns: Columns, row: list[str], broker: str) -> None:
    def cell(name: str) -> str:
        return text(columns.get(row, name))

    if cell("broker") not in ("", broker):
        raise ImportFailure(say(
            "jeden súbor môže mať iba jedného brokera", "one file can contain only one broker"))
    kind, currency = cell("type").lower(), cell("currency")
    fee, tax = _optional(cell("fee")), _optional(cell("tax"))
    common: dict[str, Any] = {
        "event_id": cell("id"), "symbol": cell("symbol"), "isin": cell("isin"),
        "name": cell("name") or cell("symbol"), "country": cell("country"),
        "fees": [money(fee, cell("fee_currency") or currency)] if fee else [],
    }
    withheld = money(tax, cell("tax_currency") or currency) if tax else None
    time, asset = parse_time(cell("time")), cell("asset").lower()
    if kind not in ("interest", "split", "derivative") and asset not in ASSETS:
        raise ImportFailure(say(f"neznámy druh aktíva {asset!r}", f"unknown asset type {asset!r}"))

    if kind == "split":
        ratio = _exact(cell("quantity"))
        if ratio <= 0:
            raise ImportFailure(say("pomer delenia musí byť kladný", "the split ratio must be positive"))
        statement.add("split", time, ratio=str(ratio), **common)
        return
    amount = money(_exact(cell("amount")), currency)
    if kind in ("buy", "sell"):
        quantity = _exact(cell("quantity"))
        if quantity <= 0:
            raise ImportFailure(say("počet kusov musí byť kladný", "the quantity must be positive"))
        statement.add(kind, time, asset=asset, quantity=str(quantity), amount=amount, **common)
    elif kind == "derivative":
        statement.add("derivative_result", time, result=amount, **common)
    elif kind == "dividend":
        statement.add("dividend", time, asset=asset, amount=amount, net_of_tax=False,
                      tax_withheld=withheld, **common)
    elif kind == "interest":
        statement.add("interest", time, amount=amount, tax_withheld=withheld, **common)
    else:
        raise ImportFailure(say(f"neznámy typ {kind!r}", f"unknown type {kind!r}"))
