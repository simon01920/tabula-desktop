#!/bin/sh
# NEVER RUN: written without a Mac. Makes ReminderProbe.app beside this file. Argument: a signing identity; "-" is
# ad-hoc (the default), "none" leaves it as the linker made it.
set -eu
cd "$(dirname "$0")"
app=ReminderProbe.app
rm -rf "$app"
mkdir -p "$app/Contents/MacOS"
cat > "$app/Contents/Info.plist" <<'P'
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0"><dict>
<key>CFBundleIdentifier</key><string>sk.simondev.tabula.desktop.spike</string>
<key>CFBundleName</key><string>Tabula reminder spike</string>
<key>CFBundleExecutable</key><string>probe</string>
<key>CFBundlePackageType</key><string>APPL</string>
<key>LSUIElement</key><true/>
</dict></plist>
P
swiftc -O probe.swift -o "$app/Contents/MacOS/probe"
[ "${1:--}" = none ] || codesign --force --sign "${1:--}" "$app"
codesign -dv "$app" || true
