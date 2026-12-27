#!/bin/sh
# In a debian:trixie container (.github/workflows/release.yml): the build tools, Rust by
# rustup, the tests, the package (packaging/deb.sh), and the package installed and checked
# (the fake language servers of the tests are in Python; the program finds every library it needs, the menu entry and the icon are in place).
set -e
export DEBIAN_FRONTEND=noninteractive
apt-get update
apt-get install -y --no-install-recommends build-essential pkg-config cmake libxkbcommon-dev \
    fontconfig fonts-dejavu-core ca-certificates curl git dpkg-dev python3
if ! command -v cargo >/dev/null 2>&1; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y --profile minimal
fi
. "$HOME/.cargo/env"
git config --global --add safe.directory '*'
cargo test --release --locked
sh packaging/deb.sh
apt-get install -y ./pacotes/glove-code_*.deb
for f in /usr/bin/gcode /usr/bin/glove-code /usr/share/applications/glove-code.desktop /usr/share/icons/hicolor/256x256/apps/glove-code.png; do
    [ -e "$f" ] || { echo "ERROR: the package did not install $f"; exit 1; }
done
falta=$(ldd /usr/bin/gcode | grep "not found" || true)
[ -z "$falta" ] || { echo "ERROR: gcode does not find:"; echo "$falta"; exit 1; }
gcode --version
echo "Package checked."
