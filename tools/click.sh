#!/bin/bash
# Counts dhikr on a real Mac desktop: starts the service of an installed Riwaq, clicks the counter and looks at the number.
# Then opens the app beside it, because macOS must not take the service for the app itself.
# tools/click.sh <Riwaq.app> <picture> <folder for screenshots>   (uses the settings folder of the person who runs it)
set -euo pipefail
app=$1 picture=$2 out=$3
home="$HOME/Library/Application Support/Riwaq"
[ -e "$home" ] && { echo "$home exists already, this test would change it"; exit 1; }
mkdir -p "$home" "$out"
swiftc -O "$(dirname "$0")/click.swift" -o "$out/click"
state() {
  cat > "$home/state.json" <<J
{"running": true, "displays": {"1": "$picture"}, "pool": ["$picture", "${picture/putra/amal}"], "widgets_on": $1, "widgets": [{"kind": "dhikr", "x": 500, "y": 300, "opacity": 60, "scale": 140}, {"kind": "verse", "x": 500, "y": 900}]}
J
}
count() { python3 -c 'import json,sys; c=json.load(open(sys.argv[1])); print(c["word"], c["n"])' "$home/dhikr.json"; }
is() { [ "$1" = "$2" ] || { echo "$3: expected $2, got $1"; screencapture -x "$out/failed.png"; cat "$home/status.json"; exit 1; }; }
state true
agent="$HOME/Library/LaunchAgents/Riwaq.plist"
service="$app/Contents/Helpers/Riwaq Service.app/Contents/MacOS/riwaq-service"
"$service" & pid=$!
trap 'pkill -x riwaq-service || true' EXIT
for _ in $(seq 40); do [ "$("$out/click" where $pid)" != none ] && break; sleep 0.5; done
echo "Counter at $("$out/click" where $pid)"
sleep 3; screencapture -x "$out/before.png"
front=$("$out/click" front); files=$(ls "$home/screen")
"$out/click" tap $pid 5;  is "$(count)" "subhan 5" "5 clicks"
is "$("$out/click" front)" "$front" "the program in front"
is "$(ls "$home/screen")" "$files" "the wallpaper file"
screencapture -x "$out/after.png"
# a small picture in the log, to look at without a Mac
sips -s format jpeg -s formatOptions 45 -Z 900 "$out/after.png" --out "$out/small.jpg" >/dev/null && echo "PICTURE $(base64 < "$out/small.jpg" | tr -d '\n')"
"$out/click" tap $pid 29; is "$(count)" "hamd 1" "34 clicks"
"$out/click" menu $pid "$out/menu.png"
sips -s format jpeg -s formatOptions 45 -Z 900 "$out/menu.png" --out "$out/small.jpg" >/dev/null && echo "MENU $(base64 < "$out/small.jpg" | tr -d '\n')"
grep -q amal "$home/tray.json" || { echo "the menu did not change the wallpaper"; cat "$home/tray.json"; exit 1; }
rm "$home/tray.json"
ps -o rss=,time= -p $pid | awk '{print "Memory " int($1 / 1024) " MB, processor " $2}'
footprint $pid 2>/dev/null | grep -m1 -i footprint || true
# as if 1.1.1 was replaced: its service still runs, and the Mac would start it from its old place
sed -i '' 's/"version": *"[^"]*"/"version":"1.1.1"/' "$home/status.json"
mkdir -p "$(dirname "$agent")"; echo "<string>$app/Contents/MacOS/riwaq-service</string>" > "$agent"
open "$app"; sleep 8
pgrep -x riwaq || { echo "the app did not open beside the service"; ps ax | grep -i riwaq; exit 1; }
pkill -x riwaq
grep -q "Helpers/Riwaq Service.app" "$agent" || { echo "it would start from its old place"; exit 1; }
rm "$agent"
new=$(pgrep -x riwaq-service); [ "$new" != "$pid" ] || { echo "the old service still runs"; exit 1; }; pid=$new
state false; sleep 3
is "$("$out/click" where $pid)" none "after turning it off"
state true; sleep 3
"$out/click" tap $pid 1;  is "$(count)" "hamd 2" "after turning it on again"
echo "The counter works"
