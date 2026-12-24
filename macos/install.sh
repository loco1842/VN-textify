#!/bin/bash
# Builds the input method, puts it in ~/Library/Input Methods and registers it with macOS.
# Run it again to update. To uninstall, remove it in System Settings, then delete that app.
set -euo pipefail
cd "$(dirname "$0")"

./build.sh
app="$HOME/Library/Input Methods/VNTextify.app"
mkdir -p "$(dirname "$app")"
rm -rf "$app"
cp -R build/VNTextify.app "$app"
# Two copies share one bundle identifier, so make sure macOS launches the installed one.
lsregister=/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister
"$lsregister" -u "$PWD/build/VNTextify.app" 2>/dev/null || true
"$lsregister" -f "$app"
# macOS starts the new version the next time it is used.
killall VNTextify 2>/dev/null || true
"$app/Contents/MacOS/VNTextify" --register
