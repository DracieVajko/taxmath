"""Rozpoznanie brokera podľa obsahu súboru, nie podľa názvu."""

from __future__ import annotations

from pathlib import Path

from . import etoro, generic, ibkr, trading212, trading212_pdf, xtb
from .common import ImportFailure, Statement, read_csv, read_workbook


def load(path: Path) -> Statement:
    if not path.is_file():
        raise ImportFailure(f"súbor {path.name} neexistuje")
    suffix = path.suffix.lower()
    if suffix == ".csv":
        rows = read_csv(path)
        if not rows:
            raise ImportFailure("súbor je prázdny")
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
        raise ImportFailure("PDF nie je podporovaný výpis; zatiaľ vie appka čítať PDF výpisy Trading 212")
    else:
        raise ImportFailure(f"formát {suffix or 'bez prípony'} nie je podporený, použi .csv, .xlsx alebo PDF Trading 212")
    raise ImportFailure("výpis sa nepodarilo rozpoznať; použi vlastné CSV podľa docs/VLASTNE-CSV.md")
