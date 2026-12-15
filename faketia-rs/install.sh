#!/usr/bin/env bash
# Build FakeTIA (native Rust edition) and add it to your application menu.
#   ./install.sh            build + install to ~/.local/bin and the app menu
#   ./install.sh --uninstall
set -e
DIR="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
BIN="${HOME}/.local/bin"
APPS="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
ICONS="${XDG_DATA_HOME:-$HOME/.local/share}/icons/hicolor/scalable/apps"

if [ "$1" = "--uninstall" ]; then
  rm -f "$BIN/faketia" "$APPS/faketia.desktop" "$ICONS/faketia.svg"
  echo "FakeTIA removed."
  exit 0
fi

if ! command -v cargo >/dev/null 2>&1; then
  echo "Rust is not installed. Install it with:"
  echo "  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh"
  exit 1
fi

cd "$DIR"
cargo build --release
mkdir -p "$BIN" "$APPS" "$ICONS"
install -m 755 target/release/faketia "$BIN/faketia"
cp "$DIR/../icon.svg" "$ICONS/faketia.svg" 2>/dev/null || true
cat > "$APPS/faketia.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=FakeTIA
Comment=PLC and HMI practice simulator
Exec=$BIN/faketia %f
Icon=faketia
Terminal=false
Categories=Development;Education;
MimeType=application/x-faketia;
StartupWMClass=faketia
EOF
echo "Installed: $BIN/faketia"
echo "Start it from the application menu (FakeTIA) or run: faketia   (faketia --example opens the example project)"
