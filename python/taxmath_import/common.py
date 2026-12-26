"""Spoločné typy a prísne parsovanie. Neznáma hodnota je chyba, nie nula."""

from __future__ import annotations

import csv
import hashlib
import os
import re
import zipfile
from dataclasses import dataclass, field
from datetime import date, datetime
from decimal import Decimal, InvalidOperation
from pathlib import Path
from typing import Any
from xml.etree.ElementTree import ParseError

from defusedxml.common import DefusedXmlException

SCHEMA_VERSION = 1
MAX_FILE_BYTES = 50 * 1024 * 1024
MAX_UNPACKED_BYTES = 500 * 1024 * 1024

ISIN_PATTERN = re.compile(r"\b[A-Z]{2}[A-Z0-9]{9}[0-9]\b")
# Čiarka je oddeľovač tisícov iba v skupinách po troch: 1,234.56
THOUSANDS = re.compile(r"-?[1-9]\d{0,2}(,\d{3})+(\.\d+)?")
# Európsky zápis: 1234,56 alebo 1.234,56
DECIMAL_COMMA = re.compile(r"-?(\d+|[1-9]\d{0,2}(\.\d{3})+),\d+")
NUMBER_PATTERN = re.compile(r"-?\d+(\.\d+)?([eE][-+]?\d+)?")
DATE_FORMATS = (
    "%Y-%m-%d %H:%M:%S.%f",
    "%Y-%m-%d %H:%M:%S",
    "%Y-%m-%dT%H:%M:%S",
    "%Y-%m-%d, %H:%M:%S",
    "%Y-%m-%d %H:%M",
    "%Y-%m-%d",
    "%d/%m/%Y %H:%M:%S",
    "%d/%m/%Y %H:%M",
    "%d/%m/%Y",
    "%d.%m.%Y %H:%M:%S",
    "%d.%m.%Y",
)


def say(slovak: str, english: str) -> str:
    """Správa v jazyku aplikácie; jazyk posiela Rust v premennej TAXMATH_LANG."""
    return english if os.environ.get("TAXMATH_LANG") == "en" else slovak


class ImportFailure(Exception):
    """Výpis sa nedá spracovať; správa je určená používateľovi."""


def text(value: Any) -> str:
    return "" if value is None else str(value).strip()


def parse_decimal(value: Any) -> Decimal:
    """Číslo z výpisu; zátvorky sú mínus.

    Nejednoznačné „1,234“ sú tisíce (tak píšu anglické výpisy brokerov), „12,5“ je dvanásť a pol.
    """
    raw = re.sub(r"[\s\u00a0\u202f$€]", "", text(value))
    if raw.startswith("(") and raw.endswith(")"):
        raw = "-" + raw[1:-1]
    if THOUSANDS.fullmatch(raw):
        raw = raw.replace(",", "")
    elif DECIMAL_COMMA.fullmatch(raw):
        raw = raw.replace(".", "").replace(",", ".")
    if not NUMBER_PATTERN.fullmatch(raw):
        raise ImportFailure(say(f"neplatné číslo {text(value)!r}", f"invalid number {text(value)!r}"))
    try:
        return Decimal(raw)
    except InvalidOperation as error:
        raise ImportFailure(say(f"neplatné číslo {text(value)!r}", f"invalid number {text(value)!r}")) from error


def optional_decimal(value: Any) -> Decimal:
    return Decimal(0) if text(value) in ("", "-", "--") else parse_decimal(value)


def parse_time(value: Any) -> datetime:
    if isinstance(value, datetime):
        return value.replace(tzinfo=None)
    if isinstance(value, date):
        return datetime(value.year, value.month, value.day)
    raw = text(value)
    for pattern in DATE_FORMATS:
        try:
            return datetime.strptime(raw, pattern)
        except ValueError:
            continue
    raise ImportFailure(say(f"neplatný dátum {raw!r}", f"invalid date {raw!r}"))


def money(amount: Decimal, currency: str) -> dict[str, str]:
    """Pence (GBX) prevedie na libry, aby kurz ECB sedel."""
    currency = currency.strip()
    if currency in ("GBX", "GBp"):
        amount, currency = amount / 100, "GBP"
    if not re.fullmatch(r"[A-Z]{3}", currency):
        raise ImportFailure(say(f"neplatná mena {currency!r}", f"invalid currency {currency!r}"))
    return {"amount": format(amount.normalize(), "f"), "currency": currency}


def classify(isin: str, name: str) -> str:
    """Odhad druhu papiera z názvu. Používateľ ho môže v aplikácii opraviť."""
    upper = name.upper()
    if re.search(r"\b(ETC|ETN|ETP|PHYSICAL)\b", upper):
        return "etc"
    if re.search(r"\b(ETF|UCITS)\b", upper):
        return "etf"
    fund_brands = r"\b(ISHARES|VANGUARD|SPDR|XTRACKERS|AMUNDI|WISDOMTREE|VANECK|INVESCO)\b"
    if isin[:2] in ("IE", "LU") and re.search(fund_brands, upper):
        return "etf"
    return "stock"


@dataclass
class Statement:
    broker: str
    source_file: str
    events: list[dict[str, Any]] = field(default_factory=list)
    skipped: list[dict[str, Any]] = field(default_factory=list)
    warnings: list[str] = field(default_factory=list)
    _hashes: dict[str, int] = field(default_factory=dict)

    def add(self, kind: str, time: datetime, *, event_id: str = "", **fields: Any) -> None:
        event = {"kind": kind, "time": time.isoformat(timespec="seconds"), **fields}
        event["id"] = event_id or self._derived_id(event)
        self.events.append(event)

    def _derived_id(self, event: dict[str, Any]) -> str:
        """Rovnaký riadok v prekrývajúcom sa výpise dostane rovnaké ID."""
        digest = hashlib.sha256(repr(sorted(event.items())).encode()).hexdigest()[:16]
        self._hashes[digest] = self._hashes.get(digest, 0) + 1
        return f"{digest}-{self._hashes[digest]}"

    def skip(self, row: int, reason: str, *, important: bool) -> None:
        self.skipped.append({"row": row, "reason": reason, "important": important})

    def warn(self, message: str) -> None:
        if message not in self.warnings:
            self.warnings.append(message)

    def to_json(self) -> dict[str, Any]:
        return {
            "schema": SCHEMA_VERSION,
            "broker": self.broker,
            "source_file": self.source_file,
            "events": self.events,
            "skipped": self.skipped,
            "warnings": self.warnings,
        }


def read_csv(path: Path) -> list[list[str]]:
    check_size(path)
    try:
        with path.open(encoding="utf-8-sig", newline="") as handle:
            sample = handle.read(4096)
            handle.seek(0)
            first_line = sample.splitlines()[0] if sample else ""
            delimiter = ";" if first_line.count(";") > first_line.count(",") else ","
            return [row for row in csv.reader(handle, delimiter=delimiter)]
    except csv.Error as error:
        raise ImportFailure(say("poškodené CSV", "damaged CSV file")) from error
    except UnicodeDecodeError as error:
        raise ImportFailure(say("súbor nie je v kódovaní UTF-8", "the file is not UTF-8 text")) from error


def read_workbook(path: Path) -> dict[str, list[tuple[Any, ...]]]:
    """Vráti hodnoty všetkých hárkov, názvy malými písmenami."""
    import openpyxl

    check_size(path)
    try:
        with zipfile.ZipFile(path) as archive:
            if sum(item.file_size for item in archive.infolist()) > MAX_UNPACKED_BYTES:
                raise ImportFailure(say("súbor je po rozbalení príliš veľký", "the file is too large when unpacked"))
        book = openpyxl.load_workbook(path, read_only=False, data_only=True)
    except (zipfile.BadZipFile, KeyError, ValueError, TypeError, ParseError, DefusedXmlException) as error:
        raise ImportFailure(say("súbor nie je platný .xlsx", "the file is not a valid .xlsx")) from error
    return {
        sheet.title.strip().lower(): list(sheet.iter_rows(values_only=True))
        for sheet in book.worksheets
    }


def check_size(path: Path) -> None:
    if path.stat().st_size > MAX_FILE_BYTES:
        raise ImportFailure(say("súbor je väčší ako 50 MB", "the file is larger than 50 MB"))


class Columns:
    """Hľadá stĺpce podľa názvu, bez ohľadu na poradie a veľkosť písmen."""

    def __init__(self, header: list[Any] | tuple[Any, ...]):
        self.index = {}
        for position, name in enumerate(header):
            if text(name):
                self.index.setdefault(self.key(name), position)

    @staticmethod
    def key(name: Any) -> str:
        return re.sub(r"[^a-z0-9%]", "", text(name).lower())

    def has(self, *names: str) -> bool:
        return any(self.key(name) in self.index for name in names)

    def get(self, row: Any, *names: str) -> Any:
        for name in names:
            position = self.index.get(self.key(name))
            if position is not None and position < len(row):
                return row[position]
        return None

    def require(self, row: Any, *names: str) -> Any:
        if not self.has(*names):
            raise ImportFailure(say(
                f"vo výpise chýba stĺpec {names[0]!r}", f"the statement has no column {names[0]!r}"))
        return self.get(row, *names)
