#!/bin/bash
# Builds macos/build/VNTextify.app. With --test, runs the input method's tests instead.
set -euo pipefail
cd "$(dirname "$0")/.."

export MACOSX_DEPLOYMENT_TARGET=13.0
cargo build --release --package telex --lib
swift=(swiftc -O -target "$(uname -m)-apple-macosx$MACOSX_DEPLOYMENT_TARGET" -import-objc-header macos/telex.h
    target/release/libtelex.a)
mkdir -p macos/build

if [[ "${1:-}" == --test ]]; then
    "${swift[@]}" macos/Sources/Composition.swift macos/Tests/main.swift -o macos/build/tests
    exec macos/build/tests
fi

contents=macos/build/VNTextify.app/Contents
rm -rf macos/build/VNTextify.app
mkdir -p "$contents/MacOS" "$contents/Resources"
"${swift[@]}" macos/Sources/*.swift -o "$contents/MacOS/VNTextify"
cp macos/Info.plist "$contents/"
sips --setProperty format icns assets/extension-icon.png --out "$contents/Resources/icon.icns" >/dev/null
sips --setProperty format tiff --resampleHeightWidth 32 32 --setProperty dpiHeight 144 --setProperty dpiWidth 144 \
    assets/extension-icon.png --out "$contents/Resources/menu.tiff" >/dev/null
codesign --force --sign - macos/build/VNTextify.app
echo "Built macos/build/VNTextify.app"
