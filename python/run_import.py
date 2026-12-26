"""Použitie: python -I run_import.py VYPIS  ->  JSON na štandardnom výstupe."""

import json
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))

from taxmath_import.common import ImportFailure, say  # noqa: E402
from taxmath_import.detect import load  # noqa: E402


def main() -> int:
    sys.stdout.reconfigure(encoding="utf-8")
    sys.stderr.reconfigure(encoding="utf-8")
    if len(sys.argv) != 2:
        print(say("očakávam jeden súbor", "one file is expected"), file=sys.stderr)
        return 2
    try:
        statement = load(Path(sys.argv[1]))
    except ImportFailure as error:
        print(error, file=sys.stderr)
        return 1
    except ModuleNotFoundError as error:
        print(say(
            f"chýba balík {error.name}: python -m pip install -r requirements.txt",
            f"the package {error.name} is missing: python -m pip install -r requirements.txt"), file=sys.stderr)
        return 1
    except Exception as error:  # noqa: BLE001 - poškodený súbor nesmie skončiť výpisom zásobníka
        print(say(f"súbor sa nepodarilo prečítať ({type(error).__name__})",
                  f"the file could not be read ({type(error).__name__})"), file=sys.stderr)
        return 1
    json.dump(statement.to_json(), sys.stdout, ensure_ascii=False)
    return 0


if __name__ == "__main__":
    sys.exit(main())
