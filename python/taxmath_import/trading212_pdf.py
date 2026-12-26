"""Trading 212: PDF výpis z účtu (Activity Statement) a výpis transakcií.

Layout výpisov je pevný (A4 na šírku), preto sa riadky čítajú po tokenoch
a polia podľa stĺpcov. Neznámy riadok sa nikdy neignoruje: skončí v `skipped`.
"""

from __future__ import annotations

import re
import unicodedata
from datetime import datetime
from decimal import Decimal
from pathlib import Path
from typing import Any, Iterable

import pypdfium2 as pdfium

from .common import ISIN_PATTERN, ImportFailure, Statement, classify, money, say

BROKER = "Trading 212"
SPACE = re.compile(r"\s+")
ISO_RANGE = re.compile(r"(\d{4}-\d{2}-\d{2})(\d{2}:\d{2}:\d{2})")
EU_RANGE = re.compile(r"(\d{2})/(\d{2})/(\d{4})(\d{2}:\d{2}:\d{2})")
DIV_RANGE = re.compile(r"(\d{2})\.(\d{2})\.(\d{4})(\d{2}):(\d{2})")
NUMBER = re.compile(r"-?\d[\d.,]*")

SYMBOLS = [
    ("C$", "CAD"), ("A$", "AUD"), ("HK$", "HKD"), ("NZ$", "NZD"), ("S$", "SGD"),
    ("€", "EUR"), ("$", "USD"), ("£", "GBP"), ("¥", "JPY"), ("Kč", "CZK"), ("CHF", "CHF"), ("Fr", "CHF"),
    ("GBX", "GBX"), ("GBp", "GBX"), ("p", "GBX"), ("EUR", "EUR"), ("USD", "USD"),
    ("GBP", "GBP"), ("CAD", "CAD"), ("AUD", "AUD"), ("CZK", "CZK"), ("PLN", "PLN"),
    ("HUF", "HUF"), ("JPY", "JPY"),
]
COUNTRY_CODES = {
    "spojenestaty": "US", "usa": "US", "unitedstates": "US",
    "kanada": "CA", "canada": "CA",
    "svajciarsko": "CH", "switzerland": "CH",
    "spanielsko": "ES", "spain": "ES",
    "nemecko": "DE", "germany": "DE",
    "irsko": "IE", "ireland": "IE",
    "spojenekralovstvo": "GB", "unitedkingdom": "GB", "uk": "GB",
    "juznakorea": "KR", "southkorea": "KR", "korea": "KR",
    "cina": "CN", "china": "CN",
    "taiwan": "TW",
    "japonsko": "JP", "japan": "JP",
    "taliansko": "IT", "italy": "IT",
    "holandsko": "NL", "netherlands": "NL",
    "francuzsko": "FR", "france": "FR",
    "belgicko": "BE", "belgium": "BE",
    "svedsko": "SE", "sweden": "SE",
    "dansko": "DK", "denmark": "DK",
    "norsko": "NO", "norway": "NO",
    "finsko": "FI", "finland": "FI",
    "rakusko": "AT", "austria": "AT",
    "polsko": "PL", "poland": "PL",
    "australia": "AU", "australie": "AU",
    "brazilia": "BR", "brazil": "BR",
    "mexiko": "MX", "mexico": "MX",
    "india": "IN",
    "izrael": "IL", "israel": "IL",
    "singapur": "SG", "singapore": "SG",
    "hongkong": "HK", "luxembursko": "LU", "luxembourg": "LU",
    "portugalsko": "PT", "portugal": "PT",
    "grecko": "GR", "greece": "GR",
    "madarsko": "HU", "hungary": "HU",
    "cyprus": "CY",
}
CANONICAL = {
    "interest_cash": "Úrok v hotovosti",
    "interest_lending": "Úroková sadzba na úver",
    "free_shares": "Akciové podiely zdarma",
    "deposit": "Vklad",
    "withdrawal": "Výber",
    "cashback": "Cashback",
    "card": "Nákup kartou",
    "fee": "Poplatok",
}
CASH_PATTERNS = [
    ("interest_lending", ("urokovasadzbana uver", "urokovasadzbanauver", "sharelendinginterest")),
    ("interest_cash", ("urokvhotovosti", "interestoncash")),
    ("free_shares", ("akciovepodielyzdarma", "freesharespromotion")),
    ("fee", ("poplatokzavklad", "poplatokzavkladv", "depositfee", "poplatok", "fee")),
    ("cashback", ("cashback",)),
    ("deposit", ("vklad", "deposit", "adyen", "banktransfer")),
    ("withdrawal", ("vyber", "withdrawal")),
    ("card", ("nakupkartou", "carddebit", "cardpurchase", "kartakredit", "cardcredit")),
]


def _fold(value: str) -> str:
    text = unicodedata.normalize("NFKD", value)
    return "".join(c for c in text if not unicodedata.combining(c)).lower()


def _compact(value: str) -> str:
    return re.sub(r"[^a-z0-9]", "", _fold(value))


def _clean(value: str) -> str:
    return SPACE.sub(" ", value.replace("\u00a0", " ")).strip()


def _raw(value: str) -> str:
    return SPACE.sub("", value.replace("\u00a0", ""))


def _symbol_currency(text: str) -> str:
    raw = _clean(text)
    if not raw:
        return ""
    for symbol, currency in SYMBOLS:
        if symbol == "p":
            if re.search(r"\d\s*p\b", raw) or raw.endswith("p"):
                return currency
        elif symbol.isalpha():
            if re.search(rf"(?<![A-Za-z]){re.escape(symbol)}(?![A-Za-z])", raw):
                return currency
        elif symbol in raw:
            return currency
    return ""


def _euro_number(raw: str) -> Decimal:
    text = re.sub(r"[^0-9,.-]", "", _raw(raw))
    if not re.fullmatch(r"-?\d[\d.,]*", text):
        raise ImportFailure(say(f"neplatné číslo {raw!r}", f"invalid number {raw!r}"))
    negative = text.startswith("-")
    text = text.lstrip("-")
    if "," in text and "." in text:
        if text.rfind(",") > text.rfind("."):
            text = text.replace(".", "").replace(",", ".")
        else:
            text = text.replace(",", "")
    elif "," in text:
        text = text.replace(",", ".") if text.count(",") == 1 else text.replace(",", "")
    elif text.count(".") > 1:
        text = text.replace(".", "")
    try:
        value = Decimal(text)
    except Exception as error:
        raise ImportFailure(say(f"neplatné číslo {raw!r}", f"invalid number {raw!r}")) from error
    return -value if negative else value


def _amount(text: str) -> tuple[Decimal, str]:
    raw = _clean(text)
    match = NUMBER.search(raw.replace(" ", ""))
    if not match:
        raise ImportFailure(say(f"chýba suma v bunke {raw!r}", f"no amount in the cell {raw!r}"))
    currency = _symbol_currency(raw)
    if not currency:
        raise ImportFailure(say(f"chýba mena v bunke {raw!r}", f"no currency in the cell {raw!r}"))
    return _euro_number(match.group(0)), currency


def _number(text: str) -> Decimal:
    if not NUMBER.fullmatch(_raw(text)):
        raise ImportFailure(say(f"neplatné číslo {text!r}", f"invalid number {text!r}"))
    return _euro_number(text)


def _page_rows(page: Any) -> list[tuple[float, list[tuple[float, float, str]]]]:
    height = page.get_height()
    textpage = page.get_textpage()
    chars: list[tuple[float, float, float, str]] = []
    for index in range(textpage.count_chars()):
        char = textpage.get_text_range(index, 1)
        if char in ("\r", "\n"):
            continue
        box = textpage.get_charbox(index)
        middle = height - (box[3] + box[1]) / 2
        chars.append((middle, box[0], box[2], char))
    chars.sort(key=lambda item: (round(item[0], 1), item[1]))
    rows: list[list[Any]] = []
    for middle, x0, x1, char in chars:
        for row in rows[-4:]:
            if abs(row[0] - middle) < 3.5:
                count = len(row[1])
                row[0] = (row[0] * count + middle) / (count + 1)
                row[1].append((x0, x1, char))
                break
        else:
            rows.append([middle, [(x0, x1, char)]])
    result = []
    for middle, cells in rows:
        cells.sort(key=lambda cell: cell[0])
        result.append((middle, cells))
    return result


def _tokens(cells: Iterable[tuple[float, float, str]]) -> list[tuple[float, float, str]]:
    """Slová/čísla: medzera alebo väčšia medzera medzi znakmi token ukončí."""
    tokens: list[list[Any]] = []
    current: list[Any] | None = None
    previous_end: float | None = None
    for x0, x1, char in cells:
        if char.isspace():
            current = None
            previous_end = None
            continue
        if current is not None and previous_end is not None and x0 - previous_end <= 1.2:
            current[1] += char
            current[2] = x1
        else:
            current = [x0, char, x1]
            tokens.append(current)
        previous_end = x1
    return [(x0, x1, text) for x0, text, x1 in tokens]


def _field(tokens: Iterable[tuple[float, float, str]], left: float, right: float) -> str:
    return "".join(text for x0, _, text in tokens if left <= x0 < right)


def _line_text(cells: Iterable[tuple[float, float, str]]) -> str:
    return _clean(" ".join(text for _, _, text in _tokens(cells)))


def _is_isin(text: str) -> bool:
    return bool(ISIN_PATTERN.fullmatch(text))


def _classify_action(text: str) -> str | None:
    value = _compact(text)
    if value in ("nakup", "kupa", "buy", "kauf", "compra", "acquisto"):
        return "buy"
    if value in ("predat", "predaj", "sell", "verkauf", "venta", "vendita"):
        return "sell"
    return None


def _classify_cash(text: str) -> str:
    value = _compact(text)
    for kind, patterns in CASH_PATTERNS:
        if any(_compact(pattern) in value for pattern in patterns):
            return kind
    return "other"


class _Reader:
    def __init__(self, path: Path, statement: Statement):
        self.path = path
        self.statement = statement
        self.account = "Invest"
        self.warned_lending = False
        self.warned_free = False
        self.source_warning = False
        self.split_legs: list[dict[str, Any]] = []

    def warn(self, message: str) -> None:
        if message not in self.statement.warnings:
            self.statement.warnings.append(message)

    def skip(self, page: int, text: str, important: bool = True) -> None:
        reason = say(f"strana {page}: {text}", f"page {page}: {text}")
        if all(item["reason"] != reason for item in self.statement.skipped):
            self.statement.skip(page, reason, important=important)

    def read(self) -> None:
        try:
            document = pdfium.PdfDocument(str(self.path))
        except Exception as error:
            raise ImportFailure(say(f"PDF sa nedá otvoriť: {error}", f"the PDF cannot be opened: {error}")) from error
        try:
            if len(document) == 0:
                raise ImportFailure(say("PDF nemá žiadnu stranu", "the PDF has no pages"))
            if "trading212" not in _compact(_line_text_from_page(document[0])):
                raise ImportFailure(say("PDF nie je výpis Trading 212", "the PDF is not a Trading 212 statement"))
            for index in range(len(document)):
                rows = _page_rows(document[index])
                self._account_from_rows(rows)
                self._read_page(index + 1, rows)
        finally:
            document.close()
        self._finish_splits()
        if self.source_warning:
            self.warn(say(
                "Pri niektorej dividende chýba známa krajina zdroja; použitá predpona ISIN, over ju",
                "A dividend has no known source country; the ISIN prefix was used, check it"))
        if not self.statement.events and not self.statement.skipped:
            self.warn(say(
                "Výpis neobsahuje zdaniteľné udalosti ani nerozpoznané riadky",
                "The statement has no taxable events and no unrecognised rows"))

    def _account_from_rows(self, rows: list[tuple[float, list[tuple[float, float, str]]]]) -> None:
        for top, cells in rows[:8]:
            if top > 130:
                break
            text = _compact(_field(_tokens(cells), 0, 500))
            if "invest" in text and ("ucet" in text or "account" in text):
                self.account = "Invest"
            elif "cfd" in text and ("ucet" in text or "account" in text):
                self.account = "CFD"
            elif "crypto" in text and ("ucet" in text or "account" in text):
                self.account = "Crypto"

    def _read_page(self, page: int, rows: list[tuple[float, list[tuple[float, float, str]]]]) -> None:
        pending: dict[str, Any] | None = None

        def flush() -> None:
            nonlocal pending
            if pending is not None:
                self.skip(
                    page,
                    say("neúplný zalomený riadok transakcie", "incomplete wrapped transaction row")
                    + f" {pending.get('date', '')} {pending.get('time', '')} {pending.get('body', '')!r}",
                )
                pending = None

        def try_emit() -> None:
            nonlocal pending
            if (pending and pending.get("date") and pending.get("time") and pending.get("body")
                    and pending.get("amount")):
                row, pending = pending, None
                self._cash(page, row["date"], row["time"], row["body"], row["amount"])

        for _, cells in rows:
            tokens = _tokens(cells)
            if not tokens:
                continue
            head = _raw(_field(tokens, 0, 80))
            isin_mid = _field(tokens, 198, 292)
            line = _compact(_field(tokens, 0, 1000))

            # 1) Obchod (Activity Statement).
            if ISO_RANGE.fullmatch(head) and _is_isin(_field(tokens, 198, 263)):
                if self.account == "Invest":
                    flush()
                    self._trade(page, tokens, head)
                else:
                    self.skip(page, say(
                        f"účet {self.account} nie je v tejto verzii podporovaný",
                        f"the {self.account} account is not supported in this version"))
                continue

            # 2) Dividenda (Activity Statement).
            if _is_isin(isin_mid) and DIV_RANGE.search(_raw(_field(tokens, 445, 530))):
                flush()
                self._dividend(page, tokens)
                continue

            # 3) Hotovosť v PDF Transactions (dd/mm/yyyy v stĺpci 200..315).
            match = EU_RANGE.fullmatch(_raw(_field(tokens, 195, 315)))
            if match:
                flush()
                if self.account == "Invest":
                    self._cash_transactions(page, tokens, match)
                else:
                    self.skip(page, say(
                        f"účet {self.account} nie je v tejto verzii podporovaný",
                        f"the {self.account} account is not supported in this version"))
                continue

            # 4) Hotovosť v Activity Statemente na jednom riadku.
            match = ISO_RANGE.fullmatch(head)
            if match and _field(tokens, 285, 365):
                flush()
                self._cash(page, match.group(1), match.group(2),
                           _field(tokens, 80, 285), _field(tokens, 285, 365))
                continue

            # 5) Zalomené riadky hotovosti v Activity Statemente.
            if re.fullmatch(r"\d{4}-\d{2}-\d{2}", head):
                if pending is not None and pending.get("time"):
                    flush()
                if pending is None:
                    pending = {"date": head, "time": "", "body": "", "amount": ""}
                else:
                    pending["date"] = head
                continue
            if re.fullmatch(r"\d{2}:\d{2}:\d{2}", head):
                if pending is not None and not pending.get("time"):
                    pending["time"] = head
                    try_emit()
                else:
                    self.skip(page, say(f"osamotený čas {head}", f"a time without a transaction {head}"))
                continue
            first_x = tokens[0][0]
            if 78 <= first_x <= 105 and pending is not None:
                pending["body"] = _field(tokens, 80, 285)
                pending["amount"] = _field(tokens, 285, 365)
                try_emit()
                continue

            # 6) Neznámy dátový riadok.
            if re.match(r"^\d{4}-\d{2}-\d{2}", _raw(_field(tokens, 0, 120))) \
                    or re.match(r"^\d{2}/\d{2}/\d{4}", _raw(_field(tokens, 195, 300))):
                self.skip(page, say(
                    f"nerozpoznaný riadok {line[:90]!r}", f"unrecognised row {line[:90]!r}"))

        if pending is not None:
            if pending.get("time") and pending.get("body") and pending.get("amount"):
                self._cash(page, pending["date"], pending["time"], pending["body"], pending["amount"])
            else:
                flush()

    # ---------------------------------------------------------------- trades
    def _trade(self, page: int, tokens: Any, stamp: str) -> None:
        try:
            date, clock = stamp[:10], stamp[10:]
            ticker = _field(tokens, 100, 197).strip()
            isin = _field(tokens, 197, 263).strip()
            order = _field(tokens, 263, 326).strip()
            action = _classify_action(_field(tokens, 326, 357))
            quantity = _number(_field(tokens, 356, 400))
            price_text = _field(tokens, 400, 446)
            value_text = _field(tokens, 446, 495)
            type_text = _compact(_field(tokens, 495, 640))
            if "rozdelenie" in type_text or "split" in type_text:
                self._split_leg(page, tokens, stamp, ticker, isin, action, quantity, price_text)
                return
            if not ticker or not order or action is None or quantity <= 0:
                raise ImportFailure(
                    say("chýbajú povinné polia", "required fields are missing")
                    + f" (ticker={ticker!r}, order={order!r}, side={action!r}, quantity={quantity})"
                )
            value, currency = _amount(value_text)
            price_currency = _symbol_currency(price_text)
            if price_currency and price_currency != currency:
                raise ImportFailure(say(
                    f"mena ceny {price_currency} a hodnoty {currency} nesedia",
                    f"the price currency {price_currency} and the value currency {currency} differ"))
            fees = []
            for left, right in ((675, 720), (720, 756)):
                text = _field(tokens, left, right)
                if _clean(text) in ("", "-", "--"):
                    continue
                fee_value, fee_currency = _amount(text)
                fees.append(money(abs(fee_value), fee_currency))
            self.statement.add(
                "buy" if action == "buy" else "sell",
                datetime.fromisoformat(f"{date}T{clock}"),
                asset=classify(isin, ticker),
                quantity=str(quantity),
                amount=money(abs(value), currency),
                fees=fees,
                symbol=ticker,
                isin=isin,
                name=ticker,
            )
        except (ImportFailure, ValueError) as error:
            self.skip(page, say(f"obchod: {error}", f"trade: {error}"))

    def _split_leg(
        self, page: int, tokens: Any, stamp: str, ticker: str, isin: str,
        action: str | None, quantity: Decimal, price_text: str,
    ) -> None:
        """CZ/AJ: rozdelenie akcií je dvojica predaj starej a nákup novej pozície."""
        try:
            if action not in ("buy", "sell") or quantity <= 0 or not ticker:
                raise ImportFailure(say(
                    "rozdelenie akcií nemá smer alebo množstvo", "the stock split has no side or quantity"))
            value, currency = _amount(_field(tokens, 446, 495))
            price, price_currency = _amount(price_text)
            if price_currency != currency:
                raise ImportFailure(say(
                    f"mena ceny {price_currency} a hodnoty {currency} nesedia",
                    f"the price currency {price_currency} and the value currency {currency} differ"))
            self.split_legs.append({
                "page": page,
                "time": datetime.fromisoformat(f"{stamp[:10]}T{stamp[10:]}"),
                "ticker": ticker,
                "isin": isin,
                "action": action,
                "quantity": quantity,
                "price": abs(price),
                "value": abs(value),
                "currency": currency,
            })
        except (ImportFailure, ValueError) as error:
            self.skip(page, say(f"rozdelenie akcií: {error}", f"stock split: {error}"))

    def _finish_splits(self) -> None:
        groups: dict[tuple[str, datetime], list[dict[str, Any]]] = {}
        for leg in self.split_legs:
            groups.setdefault((leg["isin"], leg["time"]), []).append(leg)
        for legs in groups.values():
            sells = [leg for leg in legs if leg["action"] == "sell"]
            buys = [leg for leg in legs if leg["action"] == "buy"]
            if len(sells) != 1 or len(buys) != 1:
                for leg in legs:
                    self.skip(leg["page"], say(
                        f"rozdelenie akcií {leg['isin']} nemá druhú nohu",
                        f"the stock split {leg['isin']} has no second leg"))
                continue
            old, new = sells[0], buys[0]
            if old["quantity"] <= 0 or new["quantity"] <= 0:
                for leg in legs:
                    self.skip(leg["page"], say(
                        f"rozdelenie akcií {leg['isin']} má nulové množstvo",
                        f"the stock split {leg['isin']} has zero quantity"))
                continue
            ratio = new["quantity"] / old["quantity"]
            before, after = old["quantity"] * old["price"], new["quantity"] * new["price"]
            tolerance = max(old["value"], new["value"], Decimal("1")) * Decimal("0.01")
            if ratio <= 0 or abs(before - after) > tolerance or abs(old["value"] - new["value"]) > tolerance:
                for leg in legs:
                    self.skip(leg["page"], say(
                        f"rozdelenie akcií {leg['isin']} nesedí v hodnote",
                        f"the values of the stock split {leg['isin']} do not match"))
                continue
            self.statement.add(
                "split",
                old["time"],
                ratio=format(ratio, "f"),
                symbol=old["ticker"],
                isin=old["isin"],
                name=old["ticker"],
            )

    # -------------------------------------------------------------- dividends
    def _dividend(self, page: int, tokens: Any) -> None:
        try:
            ticker = _field(tokens, 0, 230).strip()
            isin = _field(tokens, 230, 292).strip()
            country_text = _compact(_field(tokens, 292, 403))
            _number(_field(tokens, 402, 450))
            dt = DIV_RANGE.search(_raw(_field(tokens, 445, 530)))
            if not dt:
                raise ImportFailure(say("chýba dátum výplaty dividendy", "the dividend payment date is missing"))
            day, month, year, hour, minute = dt.groups()
            per_text = _field(tokens, 520, 578)
            gross, currency = _amount(_field(tokens, 575, 638))
            if not currency:
                currency = _symbol_currency(per_text)
            tax = None
            wht_text = _clean(_field(tokens, 675, 727))
            if wht_text not in ("", "-", "--"):
                wht_value, wht_currency = _amount(_field(tokens, 675, 727))
                if wht_value > 0:
                    if wht_currency != currency:
                        raise ImportFailure(
                            say(f"mena zrážky {wht_currency} a dividendy {currency} nesedia",
                                f"the tax currency {wht_currency} and the dividend currency {currency} differ")
                        )
                    tax = money(wht_value, currency)
            country = COUNTRY_CODES.get(country_text)
            if country is None:
                country = "" if isin[:2] in ("XS", "EU") else isin[:2]
                self.source_warning = True
            self.statement.add(
                "dividend",
                datetime(int(year), int(month), int(day), int(hour), int(minute)),
                asset=classify(isin, ticker),
                amount=money(gross, currency),
                net_of_tax=False,
                tax_withheld=tax,
                symbol=ticker,
                isin=isin,
                name=ticker,
                country=country,
            )
        except (ImportFailure, ValueError) as error:
            self.skip(page, say(f"dividenda: {error}", f"dividend: {error}"))

    # ------------------------------------------------------------------ cash
    def _cash(self, page: int, date: str, clock: str, body: str, amount_text: str) -> None:
        kind = _classify_cash(body)
        if not _compact(body):
            return
        if kind == "other":
            self.skip(page, say(
                f"neznáma hotovostná transakcia {_clean(body)!r} {_clean(amount_text)!r}",
                f"unknown cash transaction {_clean(body)!r} {_clean(amount_text)!r}"))
            return
        try:
            amount, currency = _amount(amount_text)
        except ImportFailure as error:
            self.skip(page, say(
                f"hotovostná transakcia {body!r}: {error}", f"cash transaction {body!r}: {error}"))
            return
        if kind == "interest_cash":
            self._event("interest", date, clock, amount=money(amount, currency),
                        name="Úrok v hotovosti")
        elif kind == "interest_lending":
            if not self.warned_lending:
                self.warned_lending = True
                self.warn(
                    say(
                        "Úrok z požičiavania akcií je evidovaný ako úrokový príjem § 7. "
                        "Právny režim pôžičky cenných papierov si pred podaním over.",
                        "Share lending interest is recorded as interest income under § 7. "
                        "Check the legal treatment of securities lending before filing.",
                    )
                )
            self._event("interest", date, clock, amount=money(amount, currency),
                        name="Úroková sadzba na úver")
        elif kind == "free_shares":
            if not self.warned_free:
                self.warned_free = True
                self.warn(
                    say(
                        "Akciové podiely zdarma (promo) sú hotovostný bonus brokera, nie príjem z predaja; "
                        "over ich daňový režim.",
                        "Free shares (promotion) are a cash bonus from the broker, not sale income; "
                        "check how they are taxed.",
                    )
                )
        # Vklady, výbery, kartové platby, cashback a poplatky daňovo nerozhodujú.

    def _cash_transactions(self, page: int, tokens: Any, match: re.Match[str]) -> None:
        day, month, year, clock = match.groups()
        amount_text = _field(tokens, 0, 130)
        currency = _clean(_field(tokens, 130, 200))
        body = _field(tokens, 315, 700)
        if not re.fullmatch(r"[A-Z]{3}", currency):
            self.skip(page, say(
                f"transakcia bez meny {_clean(amount_text)!r}",
                f"transaction without a currency {_clean(amount_text)!r}"))
            return
        try:
            number = _number(amount_text)
        except ImportFailure as error:
            self.skip(page, say(f"transakcia: {error}", f"transaction: {error}"))
            return
        kind = _classify_cash(body)
        if kind == "other":
            self.skip(page, say(
                f"neznáma transakcia {_compact(body)[:60]!r} {_clean(amount_text)!r}",
                f"unknown transaction {_compact(body)[:60]!r} {_clean(amount_text)!r}"))
            return
        self._cash(page, f"{year}-{month}-{day}", clock, CANONICAL[kind],
                   f"{format(number, 'f')} {currency}")

    def _event(self, kind: str, date: str, clock: str, **fields: Any) -> None:
        self.statement.add(kind, datetime.fromisoformat(f"{date}T{clock}"), **fields)


def _line_text_from_page(page: Any) -> str:
    return " ".join(_line_text(cells) for _, cells in _page_rows(page)[:30])


def matches(path: Path) -> bool:
    try:
        document = pdfium.PdfDocument(str(path))
    except Exception:
        return False
    try:
        return len(document) > 0 and "trading212" in _compact(_line_text_from_page(document[0]))
    finally:
        document.close()


def load(path: Path) -> Statement:
    statement = Statement(BROKER, path.name)
    _Reader(path, statement).read()
    return statement
