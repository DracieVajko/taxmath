# Installation

TaxMath runs locally on your computer. You need Rust and Python; no database or
cloud account is required.

## Requirements

- Rust 1.92 or newer ([rustup.rs](https://rustup.rs)) with Cargo
- Python 3.11 or newer
- Windows, Linux or macOS desktop session

## 1. Get the source

```bash
git clone https://github.com/DracieVajko/taxmath.git
cd taxmath
```

## 2. Create the Python environment

The importers, Excel export, ECB rate download and assistant bridge live in
`python/`. The Rust core runs them with the interpreter found in `python/.venv`.

Windows (PowerShell):

```powershell
cd python
python -m venv .venv
.venv\Scripts\python -m pip install -r requirements.txt
cd ..
```

Linux / macOS:

```bash
cd python
python3 -m venv .venv
.venv/bin/python -m pip install -r requirements.txt
cd ..
```

Optional, for running tests: `.venv/Scripts/python -m pip install pytest`
(`.venv/bin/python` on Linux/macOS).

## 3. Run the desktop app

```bash
cargo run --release -p taxmath-gui
```

Try it with the bundled synthetic demo project (all names and amounts are
invented):

```bash
cargo run --release -p taxmath-gui -- samples/DEMO-projekt.json
```

The first release build takes a few minutes. The debug binary is written to
`target/debug/taxmath.exe` (`target/debug/taxmath` on Linux/macOS).

## 4. Run the command line

```bash
cargo run --release -p taxmath-cli -- --year 2026 --rates eurofxref-hist.csv \
  --xlsx podklady.xlsx statement.pdf
```

Useful flags:

- `--project FILE` – load a saved GUI project
- `--log-level error|warn|info|debug|trace`
- `--json` – print the complete report as JSON
- `--xlsx FILE` – save supporting worksheets

The CLI exits with an error when required data is missing, so it can be used
in scripts.

## 5. Exchange rates

Download the ECB history CSV (`eurofxref-hist.csv`) either:

- in the app: **Statements → Download from ECB**, or
- from the command line: `python/run_rates.py eurofxref-hist.csv`.

The app only contacts the ECB when you click that button. The downloaded file
is stored next to your project or wherever you choose.

## Find TaxMath in system search (and start at sign-in)

A release build registers itself in the system search on first start, so you
can type **TaxMath** into the Windows Start search, Spotlight (macOS) or your
Linux app launcher and open the app directly. Both entries can be changed in
the app under **Settings → System and startup**; the panel shows the real
on-disk state and the exact file paths. Sign-in start is **off** by default.

| System | Search entry | Sign-in entry |
| --- | --- | --- |
| Windows | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\TaxMath.lnk` | `%APPDATA%\Microsoft\Windows\Start Menu\Programs\Startup\TaxMath.lnk` |
| Linux | `~/.local/share/applications/taxmath.desktop` (+ icon in `~/.local/share/icons/hicolor/`) | `~/.config/autostart/taxmath.desktop` |
| macOS | `~/Applications/TaxMath.app` generated when running a bare binary; a real `.app` bundle is indexed by Spotlight itself | `~/Library/LaunchAgents/com.taxmath.app.plist` |

Notes:

- The entries are plain files (no registry entries). You may delete them by
  hand — for example the Windows Startup folder, or Task Manager's Startup
  tab. On the next app start the toggles follow the real state: a deleted
  sign-in entry is **not** recreated silently, while a search entry pointing
  at an old copy (after you move the exe) is refreshed to the new path.
- Choices are per user, stored outside any project: Windows
  `%APPDATA%\TaxMath\integration.json`, Linux `~/.config/taxmath/integration.json`,
  macOS `~/Library/Application Support/TaxMath/integration.json`.
- Debug builds never auto-register; use the toggles or the flags below.
- Set `TAXMATH_NO_SYSTEM_INTEGRATION=1` to skip the first-start registration
  entirely (manual toggles and explicit flags still work).

Headless equivalents (both binaries):

```bash
taxmath --install-integration              # register in system search
taxmath --install-integration --start-at-login
taxmath --integration-status               # paths + current state
taxmath --remove-integration               # unregister + sign-in off
```

On Windows the GUI binary is a GUI-subsystem app: from PowerShell use
`Start-Process .\taxmath.exe -ArgumentList '--install-integration' -Wait`
so the command finishes before the script continues; `taxmath-cli` with the
same flags registers the CLI binary instead of the GUI.

## Environment variables

| Variable | Meaning |
| --- | --- |
| `TAXMATH_PYTHON` | Python interpreter used for the helper scripts |
| `TAXMATH_PYTHON_DIR` | Folder containing `run_import.py` etc. |
| `TAXMATH_API_KEY` | Assistant API key (alternative to the session field) |
| `OPENAI_API_KEY` | Fallback API key for the assistant |
| `TAXMATH_NO_SYSTEM_INTEGRATION` | Skip automatic registration in system search / sign-in start |

## Troubleshooting

- **"chýba balík openpyxl" / missing module** – run the helper with the venv
  created in step 2, or set `TAXMATH_PYTHON` to that interpreter.
- **"súbor nie je v kódovaní UTF-8"** – save CSV exports as UTF-8.
- **Exchange rates missing** – download the ECB file and load it in
  **Statements → Load file**.
- **Logs** – the app writes `logs/taxmath.log` inside the working directory.
  Set the level in **Settings → Logging and diagnostics** or with
  `--log-level`.
- **Reset project** – a project is a single JSON file; open or replace it in
  the header. Keep private projects out of public repositories.
