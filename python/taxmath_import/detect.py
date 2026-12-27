"""Rozpoznanie brokera podľa obsahu súboru, nie podľa názvu."""

from __future__ import annotations

from pathlib import Path

from . import etoro, generic, ibkr, revolut, trading212, trading212_pdf, xtb
from .common import ImportFailure, Statement, read_csv, read_workbook, say


def load(path: Path) -> Statement:
    if not path.is_file():
        raise ImportFailure(say(f"súbor {path.name} neexistuje", f"the file {path.name} does not exist"))
    suffix = path.suffix.lower()
    if suffix == ".csv":
        rows = read_csv(path)
        if not rows:
            raise ImportFailure(say("súbor je prázdny", "the file is empty"))
        header = [cell.strip() for cell in rows[0]]
        if trading212.matches(header):
            return trading212.load(path)
        if ibkr.matches(rows):
            return ibkr.load(path)
        if generic.matches(header):
            return generic.load(path)
        if trading212.matches_cfd(header):
            return trading212.load_cfd(path)
    elif suffix == ".xlsx":
        sheets = read_workbook(path)
        if etoro.matches(sheets):
            return etoro.load(path, sheets)
        if xtb.matches(sheets):
            return xtb.load(path, sheets)
        for name, rows in sheets.items():
            start = generic.find_table(rows)
            if start is not None:
                return generic.load_rows(path, rows, start=start, source=f"{path.name}:{name}")
    elif suffix == ".pdf":
        if trading212_pdf.matches(path):
            return trading212_pdf.load(path)
        content = revolut.read_text(path)
        if revolut.matches(content):
            return revolut.load(path, content)
        raise ImportFailure(say(
            "toto PDF nie je podporovaný výpis; z PDF sa číta iba Trading 212 a Revolut",
            "this PDF is not a supported statement; only Trading 212 and Revolut PDFs can be read"))
    else:
        raise ImportFailure(say(
            f"formát {suffix or 'bez prípony'} nie je podporený, použi .csv, .xlsx alebo PDF z Trading 212 a Revolutu",
            f"the format {suffix or 'without extension'} is not supported, use .csv, .xlsx or a PDF from Trading 212 or Revolut"))
    raise ImportFailure(say(
        "výpis sa nepodarilo rozpoznať; použi vlastné CSV podľa návodu",
        "the statement was not recognised; use the custom CSV described in the manual"))
