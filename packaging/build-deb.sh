#!/bin/sh
# SPDX-License-Identifier: MIT
# Builds the Debian package (arm64, statically linked).  packaging/build-deb.sh [--revision rev1]
# Needs the aarch64 Rust target and aarch64-linux-gnu-gcc (see .cargo/config.toml).
# Output: dist/ZeroOptimize_<version>_<revision>_arm64.deb
set -eu
ROOT=$(cd "$(dirname "$0")/.." && pwd)
CARGO=${CARGO:-cargo}
REVISION=rev1
while [ $# -gt 0 ]; do
    case "$1" in
        --revision) shift; REVISION=$1 ;;
        *) echo "unknown option: $1" >&2; exit 2 ;;
    esac
    shift
done
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' "$ROOT/Cargo.toml" | head -1)
[ -n "$VERSION" ] || { echo "cannot read the version from Cargo.toml" >&2; exit 1; }
NAME=ZeroOptimize_${VERSION}_${REVISION}_arm64
STAGE="$ROOT/dist/deb/$NAME"
OUT="$ROOT/dist/$NAME.deb"

("$CARGO" build --release --target aarch64-unknown-linux-gnu -p zeroptimize-app)
BIN="$ROOT/target/aarch64-unknown-linux-gnu/release/zeroptimize"
[ -x "$BIN" ] || { echo "missing $BIN" >&2; exit 1; }

rm -rf "$STAGE"
install -d -m 755 "$STAGE/DEBIAN" "$STAGE/usr/bin" "$STAGE/usr/lib/zeroptimize" \
    "$STAGE/usr/share/APPLaunch/applications" "$STAGE/usr/share/APPLaunch/share/images" "$STAGE/usr/share/doc/zeroptimize"
install -m 755 "$BIN" "$STAGE/usr/bin/zeroptimize"
install -m 755 "$ROOT/packaging/zeroptimize-apply" "$STAGE/usr/lib/zeroptimize/zeroptimize-apply"
ICON=
if [ -f "$ROOT/assets/images/zeroptimize.png" ]; then
    install -m 644 "$ROOT/assets/images/zeroptimize.png" "$STAGE/usr/share/APPLaunch/share/images/zeroptimize.png"
    ICON="Icon=share/images/zeroptimize.png"
fi
cat > "$STAGE/usr/share/APPLaunch/applications/zeroptimize.desktop" <<DESKTOP
[Desktop Entry]
Type=Application
Name=ZeroOptimize
Comment=Reversible memory and power tweaks for CardputerZero
Exec=/usr/bin/zeroptimize
$ICON
Terminal=false
Categories=System;
StartupNotify=false
DESKTOP
chmod 644 "$STAGE/usr/share/APPLaunch/applications/zeroptimize.desktop"
install -m 644 "$ROOT/README.md" "$STAGE/usr/share/doc/zeroptimize/README.md"
install -m 644 "$ROOT/LICENSE" "$STAGE/usr/share/doc/zeroptimize/copyright"

SIZE=$(du -sk --exclude=DEBIAN "$STAGE" | cut -f1)
cat > "$STAGE/DEBIAN/control" <<CONTROL
Package: zeroptimize
Version: ${VERSION}-${REVISION}
Architecture: arm64
Maintainer: sukoshi1507 <17269210+sukoshi1507@users.noreply.github.com>
Installed-Size: ${SIZE}
Section: utils
Priority: optional
Depends: fonts-noto-cjk
Recommends: sudo
Description: Reversible memory and power tweaks for CardputerZero
 Shows live RAM, swap, load and temperature and applies a few tweaks one by
 one (graphics memory, swappiness, idle services, USB adapter sleep). Each
 tweak records the original value and can be put back to stock, one by one
 or all at once. Changes run through sudo with a password typed on the
 device. Statically linked Rust build.
CONTROL
mkdir -p "$ROOT/dist"
dpkg-deb --root-owner-group --build "$STAGE" "$OUT"
echo "== done: $OUT"
