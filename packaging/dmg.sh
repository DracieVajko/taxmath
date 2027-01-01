#!/usr/bin/env bash
# Obraz disku pre macOS: TaxMath.app a odkaz na Aplikácie na pretiahnutie.
# Použitie: dmg.sh <priečinok-s-TaxMath.app> <výstup.dmg>
set -euo pipefail
src=$1 out=$2
work=$(mktemp -d)
trap 'rm -rf "$work"' EXIT
cp -R "$src/TaxMath.app" "$work/"
cp "$src/LICENSE" "$work/"
ln -s /Applications "$work/Applications"
hdiutil create -volname TaxMath -srcfolder "$work" -fs HFS+ -format UDZO -ov "$out"
hdiutil verify "$out"
