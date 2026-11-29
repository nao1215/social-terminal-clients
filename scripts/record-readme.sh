#!/bin/sh
# Shared by the four doc/record-demo.sh readme entry points. Fictional data only.
set -eu
umask 077
: "${DISPLAY:?Use an existing X11 display, for example DISPLAY=:99}"
for tool in cargo python3 kitty xdotool xwininfo ffmpeg ffprobe; do
  command -v "$tool" >/dev/null || { echo "Missing command: $tool" >&2; exit 1; }
done
ROOT=$(CDPATH= cd -- "$(dirname "$0")/.." && pwd)
case "${1:-}" in
  bsky) CRATE=bluesky-terminal-client; OUTPUT=img; FIRST='Finished the trail'; DRAFT='Walks, watercolours and a well-earned lunch'; PHOTOS='burger.jpg desk.jpg owl.jpg reading.jpg' ;;
  msky) CRATE=misskey-terminal-client; OUTPUT=img; FIRST='Aquarium day'; DRAFT='Photos from our afternoon at the aquarium'; PHOTOS='fish.jpg sealions.jpg grapes.jpg aquarium.jpg' ;;
  mstdn) CRATE=mastodon-terminal-client; OUTPUT=demo; FIRST='Inspecting an ISO 8583'; DRAFT='Two views of the protocol debugging session'; PHOTOS='protocol.jpg protocol-detail.jpg' ;;
  nstr) CRATE=nostr-terminal-client; OUTPUT=demo; FIRST='An animated scene'; DRAFT='Two frames from the latest animation study'; PHOTOS='scene.jpg scene-detail.jpg' ;;
  *) echo "usage: $0 bsky|msky|mstdn|nstr" >&2; exit 2 ;;
esac
CLIENT=$1
SCROLL_STEPS=2
SCROLL_DELAY=1.4
# Mastodon's shorter cards need four moves to scroll beyond the first screen.
if [ "$CLIENT" = mstdn ]; then SCROLL_STEPS=4; SCROLL_DELAY=0.7; fi
cd "$ROOT"
# The Nostr fixture serves avatars over local TLS using the test-only CA hook.
cargo build --release --locked --workspace --bins --features terminal-kit/test-support
TARGET=$(cargo metadata --no-deps --format-version 1 | python3 -c 'import json,sys; print(json.load(sys.stdin)["target_directory"])')
BIN=$TARGET/release/$CLIENT
cd "$ROOT/crates/$CRATE"
OUT=$(pwd)/doc/$OUTPUT
WORK=$(mktemp -d)
SOCK=unix:$WORK/kitty.sock
CLASS=readmedemo-$(basename "$WORK")
KPID=""; FPID=""; SPID=""
cleanup() {
  for pid in "$FPID" "$KPID" "$SPID"; do
    if [ -n "$pid" ]; then kill "$pid" 2>/dev/null || true; wait "$pid" 2>/dev/null || true; fi
  done
  rm -rf "$WORK"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
mkdir -p "$OUT" "$WORK/home" "$WORK/config" "$WORK/cache" "$WORK/data" "$WORK/pictures"
for photo in $PHOTOS; do cp "doc/demo/$photo" "$WORK/pictures/"; done
# The fixture writes its own made-up login under WORK/cfg before readiness.
env -i PATH="$PATH" HOME="$WORK/home" LANG=C.UTF-8 LC_ALL=C.UTF-8 TZ=UTC \
  python3 doc/demo-server.py "$WORK/port" >"$WORK/server.log" 2>&1 &
SPID=$!
for _ in $(seq 1 100); do
  [ -s "$WORK/port" ] && break
  kill -0 "$SPID" 2>/dev/null || { cat "$WORK/server.log" >&2; exit 1; }
  sleep 0.1
done
[ -s "$WORK/port" ] || { cat "$WORK/server.log" >&2; echo 'Demo server timed out' >&2; exit 1; }
# No inherited account, key, proxy, kitty configuration or browser settings.
# All four config overrides are explicit as well as isolating HOME and XDG.
env -i PATH="$PATH" HOME="$WORK/home" XDG_CONFIG_HOME="$WORK/config" \
  XDG_CACHE_HOME="$WORK/cache" XDG_DATA_HOME="$WORK/data" \
  DISPLAY="$DISPLAY" XAUTHORITY="${XAUTHORITY:-$HOME/.Xauthority}" \
  LANG=C.UTF-8 LC_ALL=C.UTF-8 TZ=UTC LIBGL_ALWAYS_SOFTWARE=1 COLORTERM=truecolor \
  BSKY_CONFIG_DIR="$WORK/cfg" BSKY_CACHE_DIR=off BSKY_BROWSER=/bin/false \
  MSKY_CONFIG_DIR="$WORK/cfg" MSKY_CACHE_DIR=off MSKY_SERVERS_URL=off MSKY_BROWSER=/bin/false \
  MSTDN_CONFIG_DIR="$WORK/cfg" MSTDN_CACHE_DIR=off MSTDN_BROWSER=/bin/false \
  NSTR_CONFIG_DIR="$WORK/cfg" TERMINAL_KIT_TEST_CA="$WORK/tls/ca.pem" \
  kitty --config NONE -o linux_display_server=x11 -o remember_window_size=no \
    -o initial_window_width=1120 -o initial_window_height=700 \
    -o font_family='DejaVu Sans Mono' -o font_size=11 \
    -o confirm_os_window_close=0 -o allow_remote_control=yes \
    -o cursor_blink_interval=0 -o window_padding_width=0 \
    --listen-on "$SOCK" --class "$CLASS" --title "$CLIENT" \
    --directory "$WORK/pictures" "$BIN" >"$WORK/kitty.log" 2>&1 &
KPID=$!
W=""
for _ in $(seq 1 100); do
  # A unique class also distinguishes runs launched in separate PID namespaces.
  for id in $(xdotool search --onlyvisible --class "$CLASS" 2>/dev/null || true); do
    if xwininfo -id "$id" | grep -q IsViewable; then W=$id; break; fi
  done
  [ -n "$W" ] && break
  sleep 0.1
done
[ -n "$W" ] || { cat "$WORK/kitty.log" >&2; echo 'No kitty window' >&2; exit 1; }
xdotool windowmove "$W" 0 0
xdotool windowsize --sync "$W" 1120 700
xdotool windowraise "$W"
geometry=$(xwininfo -id "$W")
printf '%s\n' "$geometry" | grep -q 'Width: 1120'
printf '%s\n' "$geometry" | grep -q 'Height: 700'
send() { kitty @ --to "$SOCK" send-text "$1"; }
# After an image is encoded, an ignored F12 key flushes its kitty placement.
# This also refreshes cached viewer pictures and the attachment preview.
settle_picture() {
  sleep 1
  send '\033[24~'
  sleep 1
}
ready() {
  for _ in $(seq 1 60); do
    screen=$(kitty @ --to "$SOCK" get-text 2>/dev/null || true)
    if printf '%s' "$screen" | grep -Fq "$1"; then sleep 1; return; fi
    sleep 0.5
  done
  printf 'Screen never showed %s:\n%s\n' "$1" "$screen" >&2
  cat "$WORK/server.log" >&2
  exit 1
}
record() {
  ffmpeg -nostdin -loglevel error -y -f x11grab -draw_mouse 0 -window_id "$W" \
    -framerate 6 -i "$DISPLAY" -c:v libx264 -preset veryfast -crf 18 \
    -pix_fmt yuv420p "$WORK/recording.mp4" &
  FPID=$!
  sleep 1
}
stop() {
  kill -INT "$FPID"
  wait "$FPID" || true
  FPID=""
  # Keep native pixels; one palette and frame rate for every client and GIF.
  ffmpeg -nostdin -loglevel error -y -i "$WORK/recording.mp4" -vf \
    'fps=6,split[a][b];[a]palettegen=max_colors=96:stats_mode=diff[p];[b][p]paletteuse=dither=none:diff_mode=rectangle' \
    -loop 0 -final_delay 150 "$WORK/$1"
}
shot() {
  ffmpeg -nostdin -loglevel error -y -f x11grab -draw_mouse 0 -window_id "$W" \
    -i "$DISPLAY" -frames:v 1 -update 1 "$WORK/$1"
}

ready "$FIRST"
sleep 3
printf 'Recording %s timeline, pictures and thread\n' "$CLIENT"
record
sleep 2
# Scroll past the picture and video posts, then return to the picture post.
for _ in $(seq 1 "$SCROLL_STEPS"); do send j; sleep "$SCROLL_DELAY"; done
for _ in $(seq 1 "$SCROLL_STEPS"); do send k; sleep "$SCROLL_DELAY"; done
send ' '; settle_picture; sleep 1
send '\033[C'; settle_picture
send '\033'; sleep 1
send v
ready Thread
sleep 2
shot thread.png
send '\033'; settle_picture
stop demo.gif

printf 'Recording %s picture navigation and video playback\n' "$CLIENT"
send g
sleep 2
record
send ' '; settle_picture; sleep 2
send '\033[C'; settle_picture
send '\033[D'; settle_picture
send '\033'; sleep 1
send j; sleep 1
send ' '; sleep 2.5
# Both GIFs end with two seconds of an idle timeline, never a moving video.
send '\033'; settle_picture
stop viewer.gif

send g
sleep 1
send n
sleep 0.5
send "$DRAFT"
ready "$DRAFT"
send '\017'
ready Attach
send j
settle_picture
shot compose.png
# Escape the browser and discard the draft. No send/submit key is pressed.
send '\033'; sleep 0.5
send '\033'; sleep 0.5
send q

# Publish only a complete, validated set. Existing unrelated images stay put.
for name in demo.gif viewer.gif thread.png compose.png; do
  file=$WORK/$name
  [ -s "$file" ]
  dimensions=$(ffprobe -v error -select_streams v:0 -show_entries stream=width,height -of csv=s=x:p=0 "$file")
  [ "$dimensions" = 1120x700 ] || { echo "Wrong dimensions: $name $dimensions" >&2; exit 1; }
  case "$name" in
    *.gif)
      [ "$(wc -c < "$file")" -lt 3000000 ] || { echo "$name exceeds 3 MB" >&2; exit 1; }
      duration=$(ffprobe -v error -show_entries format=duration -of csv=p=0 "$file")
      awk -v d="$duration" 'BEGIN { exit !(d >= 15 && d <= 30) }'
      ;;
  esac
done
for name in demo.gif viewer.gif thread.png compose.png; do
  mv "$WORK/$name" "$OUT/$name"
  printf '%s: %s bytes, 1120x700\n' "$OUT/$name" "$(wc -c < "$OUT/$name")"
done
