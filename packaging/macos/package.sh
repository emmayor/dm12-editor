#!/bin/sh
# Builds "DM12 Editor.app" for Apple and Intel processors and zips it into dist/.
# Run from the repository root on a Mac.
set -e
version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -n 1)
export MACOSX_DEPLOYMENT_TARGET=11.0
for target in aarch64-apple-darwin x86_64-apple-darwin; do
    rustup target add "$target"
    cargo build --release --target "$target"
done

app="dist/DM12 Editor.app"
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources/font-licenses"
lipo -create -output "$app/Contents/MacOS/dm12-editor" \
    target/aarch64-apple-darwin/release/dm12-browser \
    target/x86_64-apple-darwin/release/dm12-browser
sed "s/VERSION/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
cp assets/fonts/*-OFL.txt "$app/Contents/Resources/font-licenses/"
cp LICENSE "$app/Contents/Resources/"

icons=dist/icon.iconset
mkdir -p "$icons"
for size in 16 32 128 256; do
    sips -z $size $size assets/icon/icon.png --out "$icons/icon_${size}x${size}.png" > /dev/null
done
sips -z 32 32 assets/icon/icon.png --out "$icons/icon_16x16@2x.png" > /dev/null
sips -z 64 64 assets/icon/icon.png --out "$icons/icon_32x32@2x.png" > /dev/null
cp assets/icon/icon.png "$icons/icon_128x128@2x.png"
iconutil -c icns "$icons" -o "$app/Contents/Resources/icon.icns"
rm -r "$icons"

# An ad-hoc signature: Apple processors run nothing unsigned. It does not satisfy Gatekeeper.
codesign --force --sign - "$app"
ditto -c -k --keepParent "$app" "dist/DM12-Editor-$version-macos.zip"
