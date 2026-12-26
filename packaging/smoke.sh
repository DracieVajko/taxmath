#!/usr/bin/env bash
# Overí poskladaný priečinok na ukážkových výpisoch: import, výpočet aj Excel cez pribalený Python.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
top=$(cd "$1/TaxMath" && pwd)
cli="$top/taxmath-cli"
[ -d "$top/TaxMath.app" ] && cli="$top/TaxMath.app/Contents/MacOS/taxmath-cli"
work=$(mktemp -d)
cd "$work"
"$cli" --lang en --year 2025 --rates "$root/samples/DEMO-kurzy.csv" --xlsx "$work/out.xlsx" \
  "$root"/samples/DEMO-{etoro.xlsx,ibkr.csv,trading212.csv,vlastne.csv,xtb.xlsx} | tee out.txt || true
grep -q "2025" out.txt
test -s "$work/out.xlsx"
