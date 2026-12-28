#!/bin/bash
# Собирает dist/LangSwitch.app (универсальный: Apple Silicon + Intel), dist/LangSwitch-macos.zip
# и dist/LangSwitch-macos.dmg.
# Нужны Rust и Xcode Command Line Tools.
set -euo pipefail
cd "$(dirname "$0")/../.."

export MACOSX_DEPLOYMENT_TARGET=11.0
targets=(aarch64-apple-darwin x86_64-apple-darwin)
rustup target add "${targets[@]}"
for t in "${targets[@]}"; do
    cargo build --release --locked --target "$t"
done

version=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
app=dist/LangSwitch.app
rm -rf "$app" dist/LangSwitch-macos.zip dist/LangSwitch-macos.dmg
mkdir -p "$app/Contents/MacOS" "$app/Contents/Resources"

lipo -create -output "$app/Contents/MacOS/LangSwitch" \
    "target/${targets[0]}/release/LangSwitch" "target/${targets[1]}/release/LangSwitch"
sed "s/@VERSION@/$version/g" packaging/macos/Info.plist > "$app/Contents/Info.plist"
plutil -lint "$app/Contents/Info.plist"

work=$(mktemp -d)
iconset="$work/LangSwitch.iconset"
mkdir "$iconset"
for s in 16 32 128 256; do
    sips -z $s $s assets/icon-macos.png --out "$iconset/icon_${s}x${s}.png" > /dev/null
    sips -z $((s * 2)) $((s * 2)) assets/icon-macos.png --out "$iconset/icon_${s}x${s}@2x.png" > /dev/null
done
iconutil -c icns "$iconset" -o "$app/Contents/Resources/LangSwitch.icns"
rm -rf "$work"

# Подпись без сертификата разработчика: на Apple Silicon неподписанный код не запускается вовсе.
codesign --force --sign - --identifier app.langswitch.LangSwitch "$app"
codesign --verify --strict "$app"
ditto -c -k --keepParent "$app" dist/LangSwitch-macos.zip

# Образ диска: программа и ярлык «Программ», куда её перетаскивают.
work=$(mktemp -d)
ditto "$app" "$work/LangSwitch.app"
ln -s /Applications "$work/Applications"
hdiutil create -quiet -volname "LangSwitch $version" -srcfolder "$work" -fs HFS+ -format UDZO dist/LangSwitch-macos.dmg
rm -rf "$work"
hdiutil verify -quiet dist/LangSwitch-macos.dmg
echo "dist/LangSwitch-macos.zip, dist/LangSwitch-macos.dmg — LangSwitch $version"
