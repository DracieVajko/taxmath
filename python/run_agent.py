"""Použitie: JSON požiadavky na štandardnom vstupe -> odpoveď asistenta ako JSON."""

from __future__ import annotations

import json
import os
import sys
import urllib.error
import urllib.parse
import urllib.request
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from taxmath_import.common import MAX_UNPACKED_BYTES, check_size, say  # noqa: E402

MAX_ONE_DOC = 80_000
MAX_DOCS = 150_000
MAX_ANSWER_BYTES = 10 * 1024 * 1024


class NoRedirect(urllib.request.HTTPRedirectHandler):
    """Presmerovanie by poslalo kľúč aj dokumenty na adresu, ktorú používateľ nezadal."""

    def redirect_request(self, *args: object) -> None:
        return None


OPENER = urllib.request.build_opener(NoRedirect)
DEFAULT_SYSTEM = say(
    "Si asistent v aplikácii TaxMath pre slovenské dane z investícií. "
    "Odpovedaj po slovensky, stručne a konkrétne. Keď uvádzaš čísla, povedz, z ktorého "
    "podkladu pochádzajú. Neposkytuj právne záväzné stanovisko; pri sporných veciach "
    "odporuč overenie u daňového poradcu.",
    "You are the assistant in TaxMath, an app for Slovak tax on investments. "
    "Answer in English, briefly and concretely. When you give numbers, say which source they come "
    "from. Do not give a legally binding opinion; for disputed matters recommend a tax adviser.",
)


def read_document(path: Path) -> str:
    check_size(path)
    suffix = path.suffix.lower()
    if suffix == ".pdf":
        import pypdfium2 as pdfium

        document = pdfium.PdfDocument(str(path))
        try:
            return "\n".join(document[i].get_textpage().get_text_range() for i in range(len(document)))
        finally:
            document.close()
    if suffix in (".xlsx", ".xlsm"):
        import zipfile

        import openpyxl

        with zipfile.ZipFile(path) as archive:
            if sum(item.file_size for item in archive.infolist()) > MAX_UNPACKED_BYTES:
                raise ValueError(say("súbor je po rozbalení príliš veľký", "the file is too large when unpacked"))
        book = openpyxl.load_workbook(path, read_only=True, data_only=True)
        lines: list[str] = []
        for sheet in book.worksheets:
            lines.append(f"# {say('hárok', 'sheet')} {sheet.title}")
            for row in sheet.iter_rows(values_only=True):
                if any(value is not None for value in row):
                    lines.append("\t".join("" if value is None else str(value) for value in row))
        return "\n".join(lines)
    return path.read_text(encoding="utf-8", errors="replace")


def documents(paths: list[str]) -> str:
    parts: list[str] = []
    for raw in paths:
        path = Path(raw)
        try:
            text = read_document(path)
        except Exception as error:  # noqa: BLE001 - dôvod patrí používateľovi
            parts.append(f"# {path.name}\n({say('dokument sa nepodarilo prečítať', 'the document could not be read')}: {error})")
            continue
        parts.append(f"# {path.name}\n{text[:MAX_ONE_DOC]}")
    joined = "\n\n".join(parts)
    if len(joined) > MAX_DOCS:
        joined = joined[:MAX_DOCS] + "\n… " + say("(dokumenty skrátené)", "(documents shortened)")
    return joined


def endpoint_url(value: str) -> str:
    url = value.strip() or "https://api.openai.com/v1"
    return url if url.endswith("/chat/completions") else url.rstrip("/") + "/chat/completions"


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    try:
        request = json.load(sys.stdin)
    except ValueError as error:
        print(say(f"neplatná požiadavka: {error}", f"invalid request: {error}"), file=sys.stderr)
        return 2
    messages = list(request.get("messages", []))
    system = DEFAULT_SYSTEM
    summary = (request.get("context") or "").strip()
    if summary:
        system += f"\n\n{say('Výsledok výpočtu', 'Calculated result')}:\n{summary}"
    context = documents([str(p) for p in request.get("docs", [])])
    if context:
        system += f"\n\n{say('Dokumenty používateľa (podklady)', 'User documents')}:\n{context}"
    payload = {
        "model": request.get("model") or "gpt-4o-mini",
        "messages": [{"role": "system", "content": system}] + messages,
        "temperature": 0.2,
    }
    key = (
        request.get("api_key")
        or os.environ.get("TAXMATH_API_KEY")
        or os.environ.get("OPENAI_API_KEY")
        or ""
    )
    url = endpoint_url(request.get("endpoint", ""))
    parsed = urllib.parse.urlparse(url)
    local = parsed.hostname in ("localhost", "127.0.0.1", "::1")
    if parsed.scheme != "https" and not (parsed.scheme == "http" and local):
        print(say(
            "adresa musí začínať https:// (http je povolené len pre localhost)",
            "the address must start with https:// (http is allowed only for localhost)"), file=sys.stderr)
        return 1
    http = urllib.request.Request(
        url,
        data=json.dumps(payload, ensure_ascii=False).encode("utf-8"),
        headers={"Content-Type": "application/json"},
    )
    if key:
        http.add_header("Authorization", f"Bearer {key}")
    try:
        with OPENER.open(http, timeout=180) as response:
            data = json.loads(response.read(MAX_ANSWER_BYTES).decode("utf-8"))
    except urllib.error.HTTPError as error:
        body = " ".join(error.read(2000).decode("utf-8", "replace").split())[:300]
        print(say(f"server vrátil {error.code}: {body}", f"the server returned {error.code}: {body}"), file=sys.stderr)
        return 1
    except Exception as error:  # noqa: BLE001 - sieťová chyba
        print(say(f"pripojenie zlyhalo: {error}", f"the connection failed: {error}"), file=sys.stderr)
        return 1
    try:
        answer = data["choices"][0]["message"]["content"] or ""
    except (KeyError, IndexError, TypeError):
        print(say(
            "odpoveď nemá očakávaný tvar choices[0].message.content",
            "the answer does not have the expected form choices[0].message.content"), file=sys.stderr)
        return 1
    json.dump({"answer": answer}, sys.stdout, ensure_ascii=False)
    return 0


if __name__ == "__main__":
    sys.exit(main())
