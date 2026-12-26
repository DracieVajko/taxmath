#!/usr/bin/env bash
# Poskladá priečinok TaxMath na zverejnenie: program, skripty importu a vlastný Python.
# Použitie: stage.sh <rust-target> <python.tar.gz> <výstup>
set -euo pipefail
target=$1 runtime=$2 out=$3
root=$(cd "$(dirname "$0")/.." && pwd)
version=$(sed -n 's/^version = "\(.*\)"/\1/p' "$root/Cargo.toml" | head -1)
built="$root/target/$target/release"
top="$out/TaxMath"
test ! -e "$top" || { echo "$top už existuje"; exit 1; }
mkdir -p "$top"

case "$target" in
  *windows*)
    app=$top; suffix=.exe; interpreter=python.exe
    cp "$built/taxmath.exe" "$top/taxmath.exe" ;;
  *linux*)
    app=$top; suffix=; interpreter=bin/python3
    cp "$built/taxmath" "$top/taxmath"
    cp "$root/packaging/taxmath.desktop" "$top/" ;;
  *apple*)
    contents="$top/TaxMath.app/Contents"
    app="$contents/Resources"; suffix=; interpreter=bin/python3
    mkdir -p "$contents/MacOS" "$app" "$out/icon.iconset"
    cp "$built/taxmath" "$contents/MacOS/TaxMath"
    sed "s/@VERSION@/$version/g" "$root/packaging/Info.plist" > "$contents/Info.plist"
    for size in 16 32 128 256; do
      sips -z $size $size "$root/packaging/taxmath.png" --out "$out/icon.iconset/icon_${size}x${size}.png" >/dev/null
    done
    iconutil -c icns "$out/icon.iconset" -o "$app/taxmath.icns" ;;
esac

if [ "$app" = "$top" ]; then
  cp "$built/taxmath-cli$suffix" "$top/"
else
  cp "$built/taxmath-cli" "$contents/MacOS/"
fi
mkdir -p "$app/python/runtime" "$app/packaging"
cp "$root"/python/run_*.py "$app/python/"
cp -R "$root/python/taxmath_import" "$app/python/"
cp "$root"/packaging/taxmath.{ico,png,svg} "$app/packaging/"
cp "$root/LICENSE" "$top/"
[ "$app" = "$top" ] || cp "$root/LICENSE" "$app/"

tar -xzf "$runtime" -C "$app/python/runtime" --strip-components 1
python="$app/python/runtime/$interpreter"
"$python" -m pip install --quiet --disable-pip-version-check --no-warn-script-location \
  --require-hashes --only-binary :all: -r "$root/python/requirements.lock"
"$python" -m pip uninstall --quiet --yes pip
# Okná, testy a hlavičky Pythonu import nepotrebuje.
for name in tkinter idlelib turtledemo ensurepip lib2to3 test; do
  find "$app/python/runtime" -type d -name "$name" -prune -exec rm -rf {} +
done
rm -rf "$app/python/runtime"/{include,tcl,share}
find "$app/python" -type d -name __pycache__ -prune -exec rm -rf {} +
touch "$app/.taxmath-release"

if [[ "$target" == *apple* ]]; then
  # Podpis bez certifikátu: stačí na spustenie na Apple Silicon, nenahrádza notarizáciu.
  codesign --force --deep --sign - "$top/TaxMath.app"
  codesign --verify "$top/TaxMath.app"
fi
