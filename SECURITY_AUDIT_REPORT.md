# Bezpečnostná kontrola

Stav k 26. 12. 2026, verzia 0.2.0. Kontrolu robil autor zmien s pomocou nástrojov, nie nezávislý audítor.

Doplnené 31. 12. 2026 (maintenance): minimálny bump závislostí v `Cargo.lock` (`zbus`/`zbus_macros` 5.19.2, `zvariant` 5.15.2, `zvariant_utils` 4.2.1) pre opraviteľné OSV nálezy; bez zmeny aplikačného kódu.

Doplnené 1. 1. 2027 (verzia 0.4.0): `gitleaks` na celej histórii bez nálezu; `semgrep p/default` bez nálezu;
`pip-audit` na `requirements.lock` bez nálezu; `zbus` zvýšený na 5.19.3 (RUSTSEC-2026-0752, stredná závažnosť).
Zostávajú iba upozornenia bez dostupnej opravy: `chrono` RUSTSEC-2026-0543 a neudržiavané `zbus_names`,
`zvariant`, `zvariant_derive` (Linux, tranzitívne cez `rfd`). Nové inštalátory: Windows inštaluje bez práv
správcu do profilu používateľa; `.deb` do `/opt/taxmath` bez skriptov pri inštalácii a bez automatickej
aktualizácie (aplikácia len oznámi novú verziu). Inštalátory nie sú podpísané.

## Čo aplikácia chráni

Výpisy a projekty s osobnými finančnými údajmi, kľúč asistenta a počítač, na ktorom beží. Nedôveryhodné vstupy sú výpisy,
vlastné CSV a XLSX, súbor projektu, kurzy, odpoveď asistenta a stiahnuté vydanie.

## Opravené v tejto verzii

| Problém | Oprava |
| --- | --- |
| „Update from GitHub“ prepisoval zdrojové súbory v pracovnom priečinku bez overenia obsahu | Sťahuje sa iba zverejnené vydanie cez HTTPS, pred výmenou sa overí SHA-256 zo `SHA256SUMS` aj z GitHub API, pri chybe sa vrátia pôvodné súbory. Kópia zostavená zo zdrojov sa neprepisuje. |
| Asistent nasledoval presmerovanie, takže kľúč a dokumenty mohli odísť na inú adresu | Presmerovania sú vypnuté, odpoveď aj dokumenty majú limit veľkosti. |
| Extrémne čísla vo výpise alebo projekte ukončili program | Hodnoty mimo rozumného rozsahu sú chyba v zozname, výpočet pokračuje. |
| Zaseknutý import nemal časový limit | Pomocný proces sa po piatich minútach ukončí. |
| Python sa spúšťal s používateľskými cestami a premennými prostredia | Beží izolovane (`-I`), bez zápisu `.pyc`. |
| Odkaz v ponuke Štart sa vytváral s obídením politiky PowerShellu | Obídenie je preč, systémové programy sa volajú plnou cestou. |
| Záznam o behu vznikal v aktuálnom priečinku a obsahoval celé cesty | Je v priečinku používateľa, pri kopírovaní sa domovská cesta skryje. |

## Čo platí ďalej

- XLSX a PDF majú limit veľkosti po rozbalení, XML sa číta cez `defusedxml`.
- Text z výpisov sa v Exceli zapisuje ako text, nie ako vzorec.
- Kľúč asistenta sa neukladá. Adresa musí byť `https://`, výnimkou je server v tom istom počítači.
- GitHub Actions majú akcie pripnuté na SHA commitu a právo iba na čítanie; zápis má jediná úloha, ktorá zverejňuje vydanie.
- Pribalený Python a jeho balíky sú pripnuté na verziu a SHA-256.

## Nástroje

| Nástroj | Výsledok |
| --- | --- |
| `cargo audit` | bez známej zraniteľnosti; 4 upozornenia na neudržiavané balíky (`chrono`, a iba v Linuxe `zbus_names`, `zvariant`, `zvariant_derive`), náhrada zatiaľ nie je |
| `gitleaks` nad históriou | 0 nálezov |
| `gitleaks` nad priečinkom | 3 nálezy, všetky v nesledovanom `python/.venv` v cudzích balíkoch |
| `gitleaks detect --source .` (31. 12. 2026) | 0 nálezov (13 commitov) |
| `osv-scanner -r .` (31. 12. 2026, po bumpe) | 0 Medium/High/Critical; 4 Unknown bez fixu: `chrono 0.4.46` (RUSTSEC-2026-0543), `zbus_names 4.3.5` (RUSTSEC-2026-0371), `zvariant 5.15.2` (RUSTSEC-2026-0370), `zvariant_derive 5.15.1` (RUSTSEC-2026-0372) |
| `trivy fs --scanners vuln,secret,misconfig` v0.77.0 (31. 12. 2026) | 0 vulnerabilities / 0 secrets / 0 misconfigurations (scanovaný `Cargo.lock`; žiadne IaC config súbory) |
| `semgrep --config auto --error` (31. 12. 2026) | 0 findings (333 rules, 153 súborov) |
| `cargo test --workspace --locked` + `pytest python/tests -q` (31. 12. 2026) | PASS (Rust workspace zelený; 61 Python testov passed) |

## Zostávajúce riziká

- Kontrolný súčet aj vydanie sú na GitHube. Chráni to pred poškodením a zámenou súboru, nie pred ovládnutím účtu, ktorý
  vydania zverejňuje. Programy nie sú podpísané certifikátom.
- Projekt je obyčajný nešifrovaný súbor. Kto má prístup k počítaču, môže ho prečítať.
- PDF číta knižnica PDFium bez samostatného sandboxu; otváraj iba výpisy od brokera.
- Asistentovi posielaš dokumenty dobrovoľne. O tom, čo s nimi služba urobí, rozhodujú jej podmienky.

Chybu nahlás cez [GitHub](https://github.com/DracieVajko/taxmath/issues) bez osobných údajov a skutočných výpisov.
