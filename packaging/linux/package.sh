#!/bin/sh
# Packs the release build into dist/. Run from the repository root.
set -e
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
name="DM12-Editor-$version-linux-$(uname -m)"
folder="dist/$name"
mkdir -p "$folder/font-licenses"
cp target/release/dm12-browser "$folder/dm12-editor"
cp assets/icon/icon.png "$folder/dm12-editor.png"
cp packaging/linux/dm12-editor.desktop packaging/linux/install.sh README.md LICENSE "$folder/"
cp assets/fonts/*-OFL.txt "$folder/font-licenses/"
chmod +x "$folder/dm12-editor" "$folder/install.sh"
tar -C dist -czf "dist/$name.tar.gz" "$name"
