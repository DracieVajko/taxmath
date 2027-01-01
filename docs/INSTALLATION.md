# Inštalácia / Installation

## Slovensky

### Windows

**Inštalátor:** stiahni `TaxMath-windows-x64-setup.exe` a spusti ho. Inštaluje sa iba pre teba (bez práv
správcu) do `%LOCALAPPDATA%\Programs\TaxMath`; odinštalovať sa dá v **Nastavenia → Aplikácie**.

**Prenosná verzia:**

1. Stiahni `TaxMath-windows-x64.zip` zo stránky [Releases](https://github.com/DracieVajko/taxmath/releases).
2. Klikni naň pravým tlačidlom, zvoľ **Extrahovať všetko** a vyber priečinok, kde má aplikácia zostať.
3. Spusti `taxmath.exe`.

Program nemá platený podpis, preto sa môže ukázať okno SmartScreen. Ak súbor pochádza zo stránky vyššie,
zvoľ **Ďalšie informácie** a **Napriek tomu spustiť**. Aplikácia sa po prvom spustení pridá do ponuky Štart.

### macOS

**Obraz disku:** otvor `TaxMath-macos-arm64.dmg` (Apple Silicon) alebo `TaxMath-macos-x64.dmg` (Intel) a
pretiahni `TaxMath.app` do priečinka Aplikácie. Alebo prenosná verzia:

1. Stiahni `TaxMath-macos-arm64.tar.gz` (Apple Silicon) alebo `TaxMath-macos-x64.tar.gz` (Intel) a rozbaľ ho.
2. Presuň `TaxMath.app` do priečinka Aplikácie.
3. Aplikácia nie je notarizovaná. Keď ju systém pri prvom otvorení zastaví, povoľ ju v
   **Nastavenia systému → Súkromie a bezpečnosť → Napriek tomu otvoriť**.

### Linux

Debian a Ubuntu (22.04 a novšie): `sudo apt install ./TaxMath-linux-x64.deb`, potom TaxMath nájdeš v ponuke.
Novú verziu nainštaluješ rovnako; aplikácia ti iba oznámi, že vyšla. Prenosná verzia:

```bash
tar -xzf TaxMath-linux-x64.tar.gz
./TaxMath/taxmath
```

Treba grafické prostredie s OpenGL. Zostavené na Ubuntu 22.04, na starších systémoch nemusí fungovať.

### Overenie súboru

Pri vydaní je súbor `SHA256SUMS`. Hodnota sa musí zhodovať s výsledkom príkazu:

```powershell
Get-FileHash TaxMath-windows-x64.zip
```

```bash
sha256sum -c --ignore-missing SHA256SUMS      # macOS: shasum -a 256 SÚBOR
```

### Aktualizácia

**Nastavenia → Aktualizácie → Skontrolovať teraz**. Aplikácia stiahne nové vydanie, overí jeho SHA-256 a až potom
vymení svoje súbory. Vlastné projekty v tom istom priečinku nechá na mieste. Dá sa zapnúť aj kontrola raz denne;
tá iba oznámi novú verziu. Priečinok s aplikáciou musí byť zapisovateľný.

### Odinštalovanie

V **Nastavenia → Systém a spustenie** vypni obe voľby a zmaž priečinok aplikácie. Nastavenia, záznam o behu a stiahnuté
kurzy sú v priečinkoch uvedených nižšie.

## English

Download the archive for your system from [Releases](https://github.com/DracieVajko/taxmath/releases), unpack it to a
folder you can write to and start `taxmath.exe`, `TaxMath.app` or `./TaxMath/taxmath`. The files are not signed with a
paid certificate, so Windows SmartScreen or macOS Gatekeeper warns on the first start. Compare the file with `SHA256SUMS`
if you want to be sure. Updating: **Settings → Updates**. The download is verified against its SHA-256 before anything
is replaced. To build it yourself, follow the [README](../README.md#build-from-source).

## Files the app creates

| | Windows | Linux | macOS |
| --- | --- | --- | --- |
| Start menu entry | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\TaxMath.lnk` | `~/.local/share/applications/taxmath.desktop` and an icon | the `.app` itself |
| Start at sign-in (off by default) | the same path with `Startup\TaxMath.lnk` | `~/.config/autostart/taxmath.desktop` | `~/Library/LaunchAgents/com.taxmath.app.plist` |
| Preferences | `%APPDATA%\TaxMath\` | `~/.config/taxmath/` | `~/Library/Application Support/TaxMath/` |
| Rates and log | `%LOCALAPPDATA%\TaxMath\` | `~/.local/share/taxmath/` | `~/Library/Application Support/TaxMath/` |

A build from source registers itself only when it is a release build. `TAXMATH_NO_SYSTEM_INTEGRATION=1` turns the automatic
registration off. The same can be done without a window:

```bash
taxmath --integration-status
taxmath --install-integration [--start-at-login]
taxmath --remove-integration
```

On Windows `taxmath.exe` has no console; use `Start-Process .\taxmath.exe -ArgumentList '--install-integration' -Wait`.

## Environment variables

| Variable | Meaning |
| --- | --- |
| `TAXMATH_PYTHON` | Python used for the statement readers |
| `TAXMATH_PYTHON_DIR` | folder with `run_import.py` |
| `TAXMATH_API_KEY`, `OPENAI_API_KEY` | key for the assistant |
| `TAXMATH_NO_SYSTEM_INTEGRATION` | no automatic registration in system search |

## When something does not work

- **Import says that Python or a package is missing**: this concerns builds from source; create `python/.venv` as in the README.
  In a downloaded release the `python` folder has to stay next to the program.
- **Anything else**: **Settings → When something does not work → Copy the log**. Read it before sending it to anyone.
