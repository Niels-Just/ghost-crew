#!/bin/bash
# Build Ghost Crew and start it now and at every login.  ./install.sh --remove takes it away again.
set -euo pipefail
cd "$(dirname "$0")"

label=local.ghostcrew
app="$HOME/Library/Application Support/GhostCrew"
agent="$HOME/Library/LaunchAgents/$label.plist"
domain="gui/$(id -u)"

stop() {
    launchctl bootout "$domain/$label" 2>/dev/null || return 0
    # wait until it is really gone; starting it again too early fails
    for _ in {1..50}; do launchctl print "$domain/$label" >/dev/null 2>&1 || return 0; sleep 0.1; done
}

if [ "${1:-}" = --remove ]; then
    stop
    rm -f "$agent" "$app/crew" "$app"/assets/*.png
    rmdir "$app/assets" "$app" 2>/dev/null || true
    echo "Ghost Crew has left the ship."
    exit
fi

cargo build --release
program="${CARGO_TARGET_DIR:-target}/release/crew"

stop
mkdir -p "$app/assets" "$(dirname "$agent")"
cp "$program" "$app/crew"
cp assets/*.png "$app/assets/"

# KeepAlive: start again after a crash, but not after quitting with a right click
cat > "$agent" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key><string>$label</string>
    <key>ProgramArguments</key>
    <array><string>$app/crew</string><string>$app/assets</string></array>
    <key>RunAtLoad</key><true/>
    <key>KeepAlive</key><dict><key>SuccessfulExit</key><false/></dict>
    <key>LimitLoadToSessionType</key><string>Aqua</string>
    <key>ProcessType</key><string>Interactive</string>
</dict>
</plist>
PLIST
launchctl bootstrap "$domain" "$agent"
echo "Ghost Crew is aboard."
