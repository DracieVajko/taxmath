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

sys.path.insert(0, str(Path(__file__).resolve().parent))

from taxmath_import.common import say  # noqa: E402

HEADER = PatternFill("solid", fgColor="1F3A4D")
SEVERITY = {"error": say("Chyba", "Error"), "review": say("Skontroluj", "Check"), "info": say("Informácia", "Information")}
ASSETS = {"stock": say("Akcia", "Stock"), "etf": "ETF", "etc": "ETC / ETN", "bond": say("Dlhopis", "Bond"),
          "crypto": say("Krypto", "Crypto"), "derivative": say("Derivát", "Derivative")}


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
        [say("Stav", "Status"), say("NEÚPLNÉ, najprv vyrieš chyby v hárku Upozornenia", "INCOMPLETE, first resolve the errors in the Notices sheet") if incomplete else say("Bez chýb v dátach", "No errors in the data")],
        [say("Zdaňovacie obdobie", "Tax year"), report["year"]],
        [say("Rezidencia", "Residency"), say("SR (iné rezidencie zatiaľ nie sú podporené)", "Slovakia (other residencies are not supported yet)")],
        [say("Základ dane § 8", "Tax base § 8"), number("other_income_base")],
        [say("Daň navyše z § 8", "Additional tax from § 8"), number("tax_other_income")],
        [say("Doplatok dane § 7", "Tax due § 7"), number("tax_capital")],
        [say("Doplatok dane z dividend § 51e", "Dividend tax due § 51e"), number("tax_dividends")],
        [say("Daň z investícií spolu", "Total investment tax"), number("tax_total")],
        [say("Odhad zdravotného poistenia", "Estimated health insurance"), number("health_estimate")],
        [say("Zdaniteľné príjmy pre hranicu podania", "Taxable income for the filing threshold"), number("gross_taxable_income")],
        [say("Hranica povinnosti podať priznanie", "Filing threshold"), number("filing_threshold")],
        [say("Povinnosť podať priznanie", "Duty to file a return"), say("áno", "yes") if report["must_file"] else say("nie, podľa zadaných údajov", "no, based on the entered data")],
        [say("Termín podania a platby", "Filing and payment deadline"), report["deadline"]],
        [say("Najneskorší termín pri zahraničných príjmoch (po oznámení)", "Latest deadline with foreign income (after notification)"), report["deadline_foreign"]],
        [say("Variabilný symbol", "Payment reference (variable symbol)"), report["variable_symbol"]],
        [say("Upozornenie", "Notice"), say("Podklady nenahrádzajú daňového poradcu. Čísla pred podaním skontroluj.", "This summary does not replace a tax adviser. Check the numbers before filing.")],
    ]
    sheet(book, say("Súhrn", "Summary"), [say("Položka", "Item"), say("Hodnota", "Value")], summary, [54, 46])
    form = f"{say('Riadok', 'Line')} ({'DPFOBv25' if not report['lines_verified'] else report['form']})"
    sheet(book, say("Priznanie B", "Return type B"), [form, say("Popis", "Description"), say("Hodnota", "Value")],
          [[line["place"], line["label"], Decimal(line["value"])] for line in report["lines"]], [26, 40, 18])

    disposal_header = [say("Nadobudnuté", "Acquired"), say("Predané", "Sold"), "Broker", say("Nástroj", "Instrument"), say("Názov", "Name"), say("Druh", "Type"), say("Kusy", "Quantity"),
                       say("Príjem EUR", "Income EUR"), say("Nákup EUR", "Purchase EUR"), say("Poplatky EUR", "Fees EUR"), say("Zisk EUR", "Profit EUR")]
    for title, name in ((say("Predaje zdaniteľné", "Taxable sales"), "taxable_disposals"),
                        (say("Predaje oslobodené", "Exempt sales"), "exempt_disposals"), (say("Krypto", "Crypto"), "crypto_disposals")):
        rows = [[d["acquired"] or say("CHÝBA NÁKUP", "PURCHASE MISSING"), d["sold"], d["broker"], d["instrument"], d["name"],
                 ASSETS[d["asset"]], float(d["quantity"]), Decimal(d["proceeds"]), Decimal(d["cost"]),
                 Decimal(d["sale_fees"]),
                 Decimal(d["proceeds"]) - Decimal(d["cost"]) - Decimal(d["sale_fees"])]
                for d in report[name]]
        sheet(book, title, disposal_header, rows, [13, 12, 18, 16, 34, 11, 12, 14, 14, 14, 14])
    sheet(book, say("Deriváty", "Derivatives"), [say("Dátum", "Date"), "Broker", say("Nástroj", "Instrument"), say("Príjem EUR", "Income EUR"), say("Výdavok EUR", "Expense EUR")],
          [[d["date"], d["broker"], d["name"], Decimal(d["income"]), Decimal(d["expense"])]
           for d in report["derivative_rows"]], [12, 18, 34, 14, 14])
    sheet(book, say("Dividendy a úroky", "Dividends and interest"),
          [say("Dátum", "Date"), "Broker", say("Nástroj", "Instrument"), say("Názov", "Name"), say("Štát", "Country"), say("Režim", "Regime"), say("Hrubý príjem EUR", "Gross income EUR"), say("Zahraničná daň EUR", "Foreign tax EUR")],
          [[i["date"], i["broker"], i["instrument"], i["name"], i["country"], i["regime"],
            Decimal(i["gross"]), Decimal(i["foreign_tax"])] for i in report["income_rows"]],
          [12, 18, 16, 34, 8, 9, 16, 16])
    sheet(book, say("Zápočet podľa štátov", "Credit by country"),
          [say("Režim", "Regime"), say("Štát", "Country"), say("Hrubý príjem", "Gross income"), say("Zaplatené v zahraničí", "Paid abroad"), say("Slovenská daň", "Slovak tax"), say("Zápočet", "Credit"), say("Doplatok", "Due")],
          [[regime, c["country"], *(Decimal(c[k]) for k in ("gross", "foreign_tax", "sk_tax", "credit", "due"))]
           for regime, name in (("§ 51e", "dividends"), ("§ 7", "capital")) for c in report[name]],
          [10, 8, 16, 16, 16, 16, 16])
    sheet(book, say("Upozornenia", "Notices"), [say("Závažnosť", "Severity"), say("Popis", "Description")],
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
        print(say(f"súbor sa nepodarilo uložiť: {error}", f"the file could not be saved: {error}"), file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
