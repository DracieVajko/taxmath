"""Stiahne historické denné kurzy ECB do zadaného CSV súboru."""

import io
import os
import sys
import urllib.request
import zipfile
from pathlib import Path

URL = "https://www.ecb.europa.eu/stats/eurofxref/eurofxref-hist.zip"
MEMBER = "eurofxref-hist.csv"
MAX_BYTES = 50 * 1024 * 1024


def main() -> int:
    target = Path(sys.argv[1])
    try:
        with urllib.request.urlopen(URL, timeout=30) as response:
            archive = zipfile.ZipFile(io.BytesIO(response.read(MAX_BYTES)))
        if archive.getinfo(MEMBER).file_size > MAX_BYTES:
            raise ValueError("neočakávaná veľkosť súboru")
        data = archive.read(MEMBER)
        if not data.startswith(b"Date,"):
            raise ValueError("neočakávaný obsah súboru")
        temporary = target.with_suffix(".tmp")
        temporary.write_bytes(data)
        os.replace(temporary, target)
    except (OSError, KeyError, ValueError, zipfile.BadZipFile) as error:
        print(f"kurzy ECB sa nepodarilo stiahnuť: {error}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
