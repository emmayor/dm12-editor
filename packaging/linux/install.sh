#!/bin/sh
# Installs DM12 Editor for the current user. Run from the unpacked folder: ./install.sh
# "./install.sh --remove" takes it away again; your presets and settings stay.
set -e
here=$(cd "$(dirname "$0")" && pwd)
bin="$HOME/.local/bin"
share="${XDG_DATA_HOME:-$HOME/.local/share}"
launcher="$share/applications/dm12-editor.desktop"
icon="$share/icons/hicolor/256x256/apps/dm12-editor.png"

if [ "$1" = "--remove" ]; then
    rm -f "$bin/dm12-editor" "$launcher" "$icon"
    echo "Removed. Your data stays in $share/DM12 Editor."
    exit 0
fi

install -Dm755 "$here/dm12-editor" "$bin/dm12-editor"
install -Dm644 "$here/dm12-editor.png" "$icon"
mkdir -p "$share/applications"
# The full path, as ~/.local/bin is not on every desktop's PATH.
sed "s|^Exec=.*|Exec=\"$bin/dm12-editor\"|" "$here/dm12-editor.desktop" > "$launcher"
echo "Installed. Start DM12 Editor from your applications menu."
