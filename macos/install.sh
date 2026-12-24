#!/bin/bash
# Builds the input method, puts it in ~/Library/Input Methods and adds it to the keyboard menu.
# Run it again to update. To uninstall, remove it in System Settings, then delete that app.
set -euo pipefail
cd "$(dirname "$0")"

./build.sh
app="$HOME/Library/Input Methods/VNTextify.app"
mkdir -p "$(dirname "$app")"
rm -rf "$app"
cp -R build/VNTextify.app "$app"
# macOS starts the new version the next time it is used.
killall VNTextify 2>/dev/null || true
"$app/Contents/MacOS/VNTextify" --register
