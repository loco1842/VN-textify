#!/bin/bash
# Builds macos/build/VNTextify.app. With --test, runs the input method's tests instead.
set -euo pipefail
cd "$(dirname "$0")/.."

export MACOSX_DEPLOYMENT_TARGET=13.0
# Without --target-dir, a CARGO_TARGET_DIR in the environment would put the library elsewhere.
cargo build --release --package telex --lib --target-dir target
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
swift macos/icon.swift macos/build
cp macos/build/menu.tiff "$contents/Resources/"
iconutil --convert icns macos/build/icon.iconset --output "$contents/Resources/icon.icns"
codesign --force --sign - macos/build/VNTextify.app
echo "Built macos/build/VNTextify.app"
