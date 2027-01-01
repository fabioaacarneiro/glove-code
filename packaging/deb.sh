#!/bin/sh
# Builds Glove Code and makes its Debian package (pacotes/glove-code_<version>_<arch>.deb):
# /usr/bin/gcode (and glove-code, a link), the menu entry and the icon in hicolor.
# Run it from the repository root, on Debian trixie or newer (CI: .github/workflows/release.yml).
set -e
cd "$(dirname "$0")/.."
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
case $(uname -m) in x86_64) a=amd64 ;; aarch64) a=arm64 ;; *) a=$(uname -m) ;; esac
cargo build --release --locked --bin gcode
tmp=$(mktemp -d)
install -Dm755 target/release/gcode "$tmp/usr/bin/gcode"
ln -s gcode "$tmp/usr/bin/glove-code"
install -Dm644 packaging/glove-code.desktop "$tmp/usr/share/applications/glove-code.desktop"
cargo run --release --locked --example icones -- "$tmp/usr/share/icons" >/dev/null
install -Dm644 LICENSE "$tmp/usr/share/doc/glove-code/copyright"
mkdir -p "$tmp/DEBIAN"
kb=$(du -sk "$tmp" | cut -f1)
cat > "$tmp/DEBIAN/control" <<CTL
Package: glove-code
Version: $version
Architecture: $a
Maintainer: Fabio Carneiro <fabio@Aspire5>
Installed-Size: $kb
Depends: libc6, libxkbcommon0, libwayland-client0, libwayland-egl1, libegl1, libgles2, fonts-dejavu-core
Recommends: git, glove-translate
Suggests: default-jdk
Breaks: glove (<< 0.15.254)
Replaces: glove (<< 0.15.254)
Section: devel
Priority: optional
Homepage: https://github.com/fabioaacarneiro/glove-code
Description: code editor and IDE of Glove OS
 Glove Code (gcode) edits code with the shortcuts of VS Code, language servers (LSP),
 Java with Maven and Gradle, Git, an integrated terminal and the Claude agent. It runs
 on Glove OS and on any Linux desktop with Wayland.
CTL
printf '#!/bin/sh\nset -e\ncommand -v gtk-update-icon-cache >/dev/null 2>&1 && gtk-update-icon-cache -q -t /usr/share/icons/hicolor || true\ncommand -v update-desktop-database >/dev/null 2>&1 && update-desktop-database -q /usr/share/applications || true\n' > "$tmp/DEBIAN/postinst"
chmod 755 "$tmp/DEBIAN/postinst"
mkdir -p pacotes
dpkg-deb --root-owner-group -Zxz --build "$tmp" "pacotes/glove-code_${version}_$a.deb" >/dev/null
rm -rf "$tmp"
ls -l pacotes/
