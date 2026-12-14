#!/usr/bin/env bash
# FakeTIA launcher for Linux.
# Opens index.html in an app-style browser window (Chromium/Chrome/Brave/Edge),
# falling back to Firefox or the default browser.
#   ./fakeTIA.sh             start FakeTIA
#   ./fakeTIA.sh --example   start with the example project loaded
#   ./fakeTIA.sh --install   add a "FakeTIA" entry to the application menu
set -e
DIR="$(cd "$(dirname "$(readlink -f "$0")")" && pwd)"
URL="file://$DIR/index.html"

if [ "$1" = "--install" ]; then
  APPDIR="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
  mkdir -p "$APPDIR"
  cat > "$APPDIR/fakeTIA.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=FakeTIA
Comment=PLC and HMI practice simulator
Exec="$DIR/fakeTIA.sh"
Icon=$DIR/icon.svg
Terminal=false
Categories=Development;Education;
EOF
  chmod +x "$APPDIR/fakeTIA.desktop"
  echo "Installed menu entry: $APPDIR/fakeTIA.desktop"
  exit 0
fi

[ "$1" = "--example" ] && URL="$URL#example"

# Separate profile so window size and saved projects stay with FakeTIA
PROFILE="${XDG_CONFIG_HOME:-$HOME/.config}/fakeTIA-browser"

for b in chromium chromium-browser google-chrome google-chrome-stable brave-browser microsoft-edge; do
  if command -v "$b" >/dev/null 2>&1; then
    exec "$b" --app="$URL" --user-data-dir="$PROFILE" --window-size=1600,950 --allow-file-access-from-files >/dev/null 2>&1
  fi
done
if command -v firefox >/dev/null 2>&1; then exec firefox --new-window "$URL"; fi
exec xdg-open "$URL"
