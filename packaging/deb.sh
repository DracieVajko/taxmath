#!/usr/bin/env bash
# Balík .deb pre Debian a Ubuntu: program do /opt/taxmath, spúšťač do ponuky.
# Použitie: deb.sh <priečinok-TaxMath> <verzia> <výstup.deb>
set -euo pipefail
src=$1 version=$2 out=$3
root=$(cd "$(dirname "$0")/.." && pwd)
pkg=$(mktemp -d)
trap 'rm -rf "$pkg"' EXIT
mkdir -p "$pkg/DEBIAN" "$pkg/opt" "$pkg/usr/bin" "$pkg/usr/share/applications" \
  "$pkg/usr/share/icons/hicolor/256x256/apps" "$pkg/usr/share/icons/hicolor/scalable/apps"
cp -R "$src" "$pkg/opt/taxmath"
# /opt patrí systému: aktualizácia z aplikácie tu nemá čo prepisovať, aplikácia preto
# ponúkne iba odkaz na stránku vydaní (nový .deb nainštaluje správca balíkov).
rm -f "$pkg/opt/taxmath/.taxmath-release" "$pkg/opt/taxmath/taxmath.desktop"
ln -s /opt/taxmath/taxmath "$pkg/usr/bin/taxmath"
ln -s /opt/taxmath/taxmath-cli "$pkg/usr/bin/taxmath-cli"
sed 's|^Exec=.*|Exec=/opt/taxmath/taxmath %F|' "$root/packaging/taxmath.desktop" > "$pkg/usr/share/applications/taxmath.desktop"
cp "$root/packaging/taxmath.png" "$pkg/usr/share/icons/hicolor/256x256/apps/taxmath.png"
cp "$root/packaging/taxmath.svg" "$pkg/usr/share/icons/hicolor/scalable/apps/taxmath.svg"
size=$(du -sk "$pkg/opt" | cut -f1)
cat > "$pkg/DEBIAN/control" <<CONTROL
Package: taxmath
Version: $version
Section: utils
Priority: optional
Architecture: amd64
Installed-Size: $size
Depends: libc6 (>= 2.35), libgl1, libxkbcommon0
Maintainer: DracieVajko <noreply@github.com>
Homepage: https://github.com/DracieVajko/taxmath
Description: Slovak tax on investments from broker statements
 Calculates Slovak personal income tax on investments and prepares the
 numbers for the type B return. Experimental, not tax advice.
CONTROL
dpkg-deb --root-owner-group --build "$pkg" "$out"
dpkg-deb --info "$out" >/dev/null
