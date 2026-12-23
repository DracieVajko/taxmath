"""Aktualizuje aplikáciu z GitHub repozitára.

Použitie: python -I run_update.py [KOREN_APPKY]

Najprv sa pokúsi o `git pull --ff-only`, ak je projekt git repozitár.
Inak stiahne ZIP vetvy main z GitHubu a bezpečne prepíše iba súbory repa.
Osobné dáta (data/, logs/, .git/, python/.venv/, target/, .update-*) ostávajú nedotknuté.
"""

from __future__ import annotations

import json
import os
import shutil
import subprocess
import sys
import tempfile
import urllib.request
import zipfile
from pathlib import Path

REPO = "DracieVajko/taxmath"
BRANCH = "main"
MAX_BYTES = 80 * 1024 * 1024
PROTECTED_TOP = {".git", "data", "logs", "target", "python"}
PROTECTED_PARTS = {".git", "data", "logs", "target", ".venv", "__pycache__"}


def safe_relative(name: str) -> Path | None:
    """Vráti bezpečnú relatívnu cestu zo ZIPu alebo None pre podozrivé cesty."""
    raw = name.replace("\\", "/")
    if raw.startswith("/") or (len(raw) > 1 and raw[1] == ":"):
        return None
    parts = [part for part in raw.split("/") if part not in ("", ".")]
    if not parts or any(part == ".." for part in parts):
        return None
    if any(part in PROTECTED_PARTS for part in parts):
        return None
    return Path(*parts)


def _inside(root: Path, path: Path) -> bool:
    try:
        path.resolve().relative_to(root.resolve())
        return True
    except ValueError:
        return False


def fetch_commit() -> str:
    request = urllib.request.Request(
        f"https://api.github.com/repos/{REPO}/commits/{BRANCH}",
        headers={"User-Agent": "TaxMath-updater", "Accept": "application/vnd.github+json"},
    )
    with urllib.request.urlopen(request, timeout=30) as response:
        data = json.loads(response.read(MAX_BYTES).decode("utf-8"))
    return str(data["sha"])


def download_zip(target: Path) -> None:
    url = f"https://github.com/{REPO}/archive/refs/heads/{BRANCH}.zip"
    request = urllib.request.Request(url, headers={"User-Agent": "TaxMath-updater"})
    with urllib.request.urlopen(request, timeout=120) as response:
        data = response.read(MAX_BYTES + 1)
    if len(data) > MAX_BYTES:
        raise RuntimeError("ZIP z GitHubu je príliš veľký")
    target.write_bytes(data)


def merge_from_zip(root: Path, archive: Path) -> int:
    with zipfile.ZipFile(archive) as bundle:
        members = bundle.infolist()
        total = sum(item.file_size for item in members)
        if total > MAX_BYTES:
            raise RuntimeError("Rozbalený obsah je príliš veľký")
        top = members[0].filename.split("/")[0] if members else ""
        files: list[tuple[Path, zipfile.ZipInfo]] = []
        for item in members:
            if item.is_dir():
                continue
            parts = [part for part in item.filename.replace("\\", "/").split("/") if part]
            if not parts:
                continue
            if parts[0] == top:
                parts = parts[1:]
            relative = safe_relative("/".join(parts))
            if relative is None:
                continue
            destination = root / relative
            if not _inside(root, destination):
                continue
            files.append((relative, item))
        old_manifest: list[str] = []
        manifest_path = root / ".update-manifest.json"
        if manifest_path.is_file():
            try:
                old_manifest = json.loads(manifest_path.read_text(encoding="utf-8"))
            except ValueError:
                old_manifest = []
        current = set()
        for relative, item in files:
            destination = root / relative
            if not _inside(root, destination) or any(
                part in PROTECTED_PARTS for part in relative.parts
            ):
                continue
            destination.parent.mkdir(parents=True, exist_ok=True)
            temporary = destination.with_name(destination.name + ".update-tmp")
            temporary.write_bytes(bundle.read(item.filename))
            os.replace(temporary, destination)
            current.add(relative.as_posix())
        for stale in old_manifest:
            if stale in current:
                continue
            relative = safe_relative(stale)
            if relative is None:
                continue
            candidate = root / relative
            if _inside(root, candidate) and candidate.is_file():
                candidate.unlink()
        manifest_path.write_text(
            json.dumps(sorted(current), ensure_ascii=False, indent=1), encoding="utf-8"
        )
        return len(current)


def git_pull(root: Path) -> bool:
    if not (root / ".git").exists() or shutil.which("git") is None:
        return False
    result = subprocess.run(
        ["git", "pull", "--ff-only", "--quiet"],
        cwd=root,
        capture_output=True,
        text=True,
    )
    return result.returncode == 0


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    root = Path(sys.argv[1] if len(sys.argv) > 1 else ".").resolve()
    if not (root / "Cargo.toml").is_file():
        print("neriadil som priečinok s aplikáciou (chýba Cargo.toml)", file=sys.stderr)
        return 1
    try:
        commit = fetch_commit()
    except Exception as error:  # noqa: BLE001 - sieťová chyba
        print(f"nepodarilo sa spojiť s GitHubom: {error}", file=sys.stderr)
        return 1
    state_path = root / ".update-state.json"
    try:
        previous = json.loads(state_path.read_text(encoding="utf-8")).get("commit")
    except (OSError, ValueError):
        previous = None
    if previous == commit:
        print(f"Už máš najnovšiu verziu ({commit[:8]}).")
        return 0
    updated = False
    if git_pull(root):
        updated = True
    if not updated:
        temporary: Path | None = None
        try:
            temporary = Path(tempfile.mkstemp(prefix=".update-", suffix=".zip", dir=root)[1])
            download_zip(temporary)
            count = merge_from_zip(root, temporary)
        except Exception as error:  # noqa: BLE001 - chyba siete/ZIPu
            print(f"aktualizácia zlyhala: {error}", file=sys.stderr)
            return 1
        finally:
            if temporary and temporary.exists():
                try:
                    temporary.unlink()
                except OSError:
                    pass
        state_path.write_text(json.dumps({"commit": commit, "files": count}), encoding="utf-8")
    else:
        state_path.write_text(json.dumps({"commit": commit}), encoding="utf-8")
    print(f"Aktualizované na commit {commit[:8]}. Reštartuj aplikáciu, aby sa prejavila nová verzia.")
    return 0


if __name__ == "__main__":
    sys.exit(main())
