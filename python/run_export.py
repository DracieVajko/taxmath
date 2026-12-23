"""Použitie: run_export.py CIEL.xlsx, JSON s výsledkom na štandardnom vstupe."""

from __future__ import annotations

import json
import os
import sys
from decimal import Decimal
from pathlib import Path
from typing import Any

from openpyxl import Workbook
from openpyxl.styles import Alignment, Font, PatternFill
from openpyxl.utils import get_column_letter

HEADER = PatternFill("solid", fgColor="1F3A4D")
SEVERITY = {"error": "Chyba", "review": "Skontroluj", "info": "Informácia"}
ASSETS = {"stock": "Akcia", "etf": "ETF", "etc": "ETC / ETN", "bond": "Dlhopis",
          "crypto": "Krypto", "derivative": "Derivát"}


def cell_value(value: Any) -> Any:
    """Text z výpisu sa nikdy nesmie správať ako vzorec."""
    if isinstance(value, str) and value.startswith(("=", "+", "-", "@", "\t", "\r")):
        return "'" + value
    return value


def sheet(book: Workbook, title: str, header: list[str], rows: list[list[Any]], widths: list[int]) -> None:
    page = book.create_sheet(title)
    page.append(header)
    for cell in page[1]:
        cell.font = Font(bold=True, color="FFFFFF")
        cell.fill = HEADER
        cell.alignment = Alignment(vertical="center", wrap_text=True)
    for row in rows:
        page.append([cell_value(value) for value in row])
    for position, width in enumerate(widths, start=1):
        page.column_dimensions[get_column_letter(position)].width = width
    for row in page.iter_rows(min_row=2):
        for cell in row:
            if isinstance(cell.value, Decimal):
                cell.number_format = "#,##0.00"
            elif isinstance(cell.value, str):
                cell.alignment = Alignment(vertical="top", wrap_text=True)
    page.freeze_panes = "A2"


def build(report: dict[str, Any]) -> Workbook:
    book = Workbook()
    book.remove(book.active)
    number = lambda name: Decimal(report[name])  # noqa: E731
    incomplete = any(issue["severity"] == "error" for issue in report["issues"])

    summary = [
        ["Stav", "NEÚPLNÉ, najprv vyrieš chyby v hárku Upozornenia" if incomplete else "Bez chýb v dátach"],
        ["Zdaňovacie obdobie", report["year"]],
        ["Rezidencia", "SR (iné rezidencie zatiaľ nie sú podporené)"],
        ["Základ dane § 8", number("other_income_base")],
        ["Daň navyše z § 8", number("tax_other_income")],
        ["Doplatok dane § 7", number("tax_capital")],
        ["Doplatok dane z dividend § 51e", number("tax_dividends")],
        ["Daň z investícií spolu", number("tax_total")],
        ["Odhad zdravotného poistenia", number("health_estimate")],
        ["Zdaniteľné príjmy pre hranicu podania", number("gross_taxable_income")],
        ["Hranica povinnosti podať priznanie", number("filing_threshold")],
        ["Povinnosť podať priznanie", "áno" if report["must_file"] else "nie, podľa zadaných údajov"],
        ["Termín podania a platby", report["deadline"]],
        ["Najneskorší termín pri zahraničných príjmoch (po oznámení)", report["deadline_foreign"]],
        ["Variabilný symbol", report["variable_symbol"]],
        ["Upozornenie", "Podklady nenahrádzajú daňového poradcu. Čísla pred podaním skontroluj."],
    ]
    sheet(book, "Súhrn", ["Položka", "Hodnota"], summary, [54, 46])
    form = f"Riadok ({'DPFOBv25' if not report['lines_verified'] else report['form']})"
    sheet(book, "Priznanie B", [form, "Popis", "Hodnota"],
          [[line["place"], line["label"], Decimal(line["value"])] for line in report["lines"]], [26, 40, 18])

    disposal_header = ["Nadobudnuté", "Predané", "Broker", "Nástroj", "Názov", "Druh", "Kusy",
                       "Príjem EUR", "Nákup EUR", "Poplatky EUR", "Zisk EUR"]
    for title, name in (("Predaje zdaniteľné", "taxable_disposals"),
                        ("Predaje oslobodené", "exempt_disposals"), ("Krypto", "crypto_disposals")):
        rows = [[d["acquired"] or "CHÝBA NÁKUP", d["sold"], d["broker"], d["instrument"], d["name"],
                 ASSETS[d["asset"]], float(d["quantity"]), Decimal(d["proceeds"]), Decimal(d["cost"]),
                 Decimal(d["sale_fees"]),
                 Decimal(d["proceeds"]) - Decimal(d["cost"]) - Decimal(d["sale_fees"])]
                for d in report[name]]
        sheet(book, title, disposal_header, rows, [13, 12, 18, 16, 34, 11, 12, 14, 14, 14, 14])
    sheet(book, "Deriváty", ["Dátum", "Broker", "Nástroj", "Príjem EUR", "Výdavok EUR"],
          [[d["date"], d["broker"], d["name"], Decimal(d["income"]), Decimal(d["expense"])]
           for d in report["derivative_rows"]], [12, 18, 34, 14, 14])
    sheet(book, "Dividendy a úroky",
          ["Dátum", "Broker", "Nástroj", "Názov", "Štát", "Režim", "Hrubý príjem EUR", "Zahraničná daň EUR"],
          [[i["date"], i["broker"], i["instrument"], i["name"], i["country"], i["regime"],
            Decimal(i["gross"]), Decimal(i["foreign_tax"])] for i in report["income_rows"]],
          [12, 18, 16, 34, 8, 9, 16, 16])
    sheet(book, "Zápočet podľa štátov",
          ["Režim", "Štát", "Hrubý príjem", "Zaplatené v zahraničí", "Slovenská daň", "Zápočet", "Doplatok"],
          [[regime, c["country"], *(Decimal(c[k]) for k in ("gross", "foreign_tax", "sk_tax", "credit", "due"))]
           for regime, name in (("§ 51e", "dividends"), ("§ 7", "capital")) for c in report[name]],
          [10, 8, 16, 16, 16, 16, 16])
    sheet(book, "Upozornenia", ["Závažnosť", "Popis"],
          [[SEVERITY[i["severity"]], i["text"]] for i in report["issues"]], [14, 110])
    return book


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    target = Path(sys.argv[1])
    try:
        report = json.loads(sys.stdin.buffer.read().decode("utf-8"))
        temporary = target.with_name(target.name + ".tmp")
        build(report).save(temporary)
        os.replace(temporary, target)
    except (OSError, ValueError, KeyError) as error:
        print(f"súbor sa nepodarilo uložiť: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
