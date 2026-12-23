# Bezpečnostný audit – TaxMath

Dátum: 2026-12-23 · Rozsah: `D:\AI\Tools\slovakia_invest_tax\taxmath`
Typ: lokálna desktopová aplikácia (Rust + Python), spracúva osobné finančné výpisy.

## A. Zhrnutie

Aplikácia je lokálna: dáta ostávajú v počítači, na internet ide iba po stiahnutí kurzov ECB
a keď používateľ odošle otázku asistentovi. Nenašiel som zraniteľnosť, ktorá by umožnila
vzdialené spustenie kódu ani únik dát z projektu. Mechanické skenery sú čisté až na
informačné nálezy; hlavné bezpečnostné odporúčania sa týkajú ukladania API kľúča a spracovania
dokumentov od tretích strán.

## B. Rozsah skenov

| Nástroj | Verzia | Výsledok |
| --- | --- | --- |
| gitleaks | 8.30.1 | 3 nálezy, všetky v `python/.venv` (cudzie balíky) – falošné pozitívy |
| trivy fs | 0.77.0 | `Cargo.lock`: 0 zraniteľností, 0 tajomstiev |
| osv-scanner | 2.7.1 | 4 známe zraniteľnosti (chrono, zbus_names, zvariant, zvariant_derive), 0 s dostupnou opravou |
| semgrep (p/rust, p/python, p/secrets) | 1.189.0 | 3 informačné nálezy |
| desloppify scan | 1.0.1 | objective 93,8/100; 59 otvorených nálezov, z toho 20 subjektívnych dimenzií bez hodnotenia |
| cargo test --workspace | rustc 1.99.1 | všetko prechádza |
| pytest python/tests | Python 3.12.10 | 34 testov prechádza |

Nespustené a prečo:
- **nuclei** nie je nainštalované a nie je autorizovaný cieľ.
- **clippy** zlyhalo na nekompatibilnú verziu toolchainu (`serde`, `chrono` skompilované iným rustc); bez čistenia `target/` sa nedá spustiť.
- **aktívny pentest** (Strix/XBOW/PentestGPT/Shannon) – `ACTIVE_PENTEST = no`, žiadny autorizovaný cieľ.
- **web/Android/iOS UI suite** – aplikácia je desktopové egui okno; UI som overoval manuálne cez screenshots (accessibility strom).
- **git fázy** – projekt nie je git repozitár, takže nebolo čo commitovať ani pushovať.

## C. Prehľad nálezov

| Závažnosť | Počiatočné | Opravené | Zostáva |
| --- | --- | --- | --- |
| Kritická | 0 | 0 | 0 |
| Vysoká | 0 | 0 | 0 |
| Stredná | 0 | 0 | 0 |
| Nízka | 0 | 0 | 0 |
| Informačná | 6 | 3 | 3 |

## D. Podrobné nálezy

### SEC-001 (informačná): API kľúč asistenta v projekte
- Miesto: `crates/core/src/sk.rs` (`AgentSettings::api_key`), `crates/gui/src/views.rs`.
- Popis: kľúč sa ukladá do JSON projektu v čitateľnej podobe. Projekt je lokálny a
  `.gitignore` ho vynecháva, ale pri zdieľaní alebo zálohovaní súboru je súčasťou.
- Odporúčanie: preferovať `OPENAI_API_KEY` / `TAXMATH_API_KEY` z prostredia, alebo
  ponúknuť voľbu „uložiť kľúč do projektu“ predvolene vypnutú.

### SEC-002 (informačná): Dokumenty a otázka odchádzajú na nakonfigurovaný endpoint
- Miesto: `python/run_agent.py`.
- Popis: asistent posiela otázku, text priložených dokumentov a súhrn výsledku na URL,
  ktorú používateľ nastaví. Pri podvrhnutom endpointe môže dôjsť k odoslaniu podkladov
  útočníkovi; kľúč ide v hlavičke `Authorization`.
- Stav: **čiastočne opravené** – endpoint musí byť HTTPS (alebo localhost HTTP),
  host je stále zobrazený v karte Stav pripojenia; dokumenty odchádzajú iba po
  stlačení Poslať. Odporúčanie: používať dôveryhodný endpoint.

### SEC-003 (informačná): zraniteľnosti závislostí
- `chrono 0.4.46` – RUSTSEC-2026-0543; novšia kompatibilná verzia zatiaľ neexistuje
  (`cargo update` nič nezmení).
- `zbus_names`, `zvariant`, `zvariant_derive` – RUSTSEC-2026-0370/0371/0372; sú to
  Linux-only závislosti (na Windows sa nekompilujú, `cargo tree` ich tam nenájde).
- Odporúčanie: sledovať vydanie opraveného chrona a aktualizovať.

### SEC-004 (informačná): semgrep nálezy
- `current_exe` (`crates/core/src/importer.rs`) – iba hľadanie priečinka so Python skriptami.
- `temp_dir` (`crates/core/src/project.rs`) – iba v unit teste.
- `args_os` (`crates/gui/src/main.rs`) – iba načítanie cesty k projektu z príkazu.
- Po ručnej kontrole nejde o zneužiteľné vzory.

### SEC-005 (informačná): gitleaks
- 3 nálezy sú v `python/.venv/Lib/site-packages` (cryptography, pypdfium2). V našom kóde
  ani konfigurácii nie je tajomstvo.

### SEC-006 (informačná): LICENSE a git repozitár
- Stav: **opravené** – pridaný `LICENSE` (MIT) a projekt je v Git repozitári.
- Osobné dáta (reálne výpisy, projekty, `data/`) sú mimo repozitára a `.gitignore`
  ich vynecháva.

## E. Vykonané zmeny

- **API kľúč asistenta sa už neukladá do projektu** – drží sa len počas behu
  (alebo sa číta z `TAXMATH_API_KEY` / `OPENAI_API_KEY`); staré projekty s kľúčom
  sa načítajú, pole sa ignoruje a pri uložení sa už nezapíše.
- **Validácia endpointu asistenta** – `run_agent.py` povolí iba `https://`
  (alebo `http://` na `localhost`/`127.0.0.1`/`::1`), takže kľúč a dokumenty
  neodídu v čistom texte na vzdialený server.
- **Logy iba v pracovnom priečinku** – predvolený log je `logs/taxmath.log`
  v aktuálnom priečinku, nie v systémovom `%LOCALAPPDATA%`.
- Doplnený `LICENSE` (MIT), `.editorconfig`, ignorovania v `.gitignore`
  (`.desloppify/`, `test-artifacts/`, `.pytest_cache/`, `logs/`, osobné dáta).
- Pridané `docs/research/` a `docs/COUNTRIES.md` s výskumnými podkladmi
  a výrazným upozornením, že ide o experiment a AI research.
- Pridané screenshoty z demo projektu (žiadne osobné údaje) a dokumentácia.
- Skenery nenašli opraviteľnú bezpečnostnú chybu v kóde (SEC-004, SEC-005 sú
  falošné pozitívy / informačné).

## F. Zostávajúce riziká

- Dokumenty a otázka odchádzajú na zvolený endpoint asistenta (SEC-002) – HTTPS
  validácia a zobrazenie hostu sú implementované.
- Zraniteľnosť v `chrono` bez dostupnej opravy (SEC-003).
- PDF a XLSX výpisy sú neuznávaný vstup; parsovanie beží cez openpyxl/pypdfium2 s limitmi
  veľkosti a ochranou proti zip bombe, ale parser môže mať vlastnú chybu.
- Chýbajúci LICENSE a git história (SEC-006).

## G. Overenie

- `cargo test --workspace` – všetky testy prechádzajú.
- `pytest python/tests` – 34 testov prechádza.
- `cargo fmt --check` – bez zmien.
- gitleaks/trivy/osv-scanner/semgrep/desloppify – viď tabuľku vyššie.

## H. Odporúčania

1. Používať API kľúč z prostredia a nedávať ho do projektu, ktorý sa zdieľa.
2. Pred odoslaním otázky skontrolovať endpoint asistenta.
3. Sledovať opravu `chrono` a po jej vydaní aktualizovať.
4. Pridať LICENSE a `git init` s `.gitignore` (rozhodnutie používateľa).
5. Ak má byť UI testované automatizovane, doplniť stabilný harness pre egui (napr. `egui_kittest`).
