#!/usr/bin/env bash
# The Layers 2026-12-15 round probe: the corner cutters (the selected row's
# miniature corners must carry NO theme-contrasting specks — the row fill
# color reaches the corner tips), the height resize (dragging the window's
# top edge grows the window and the list fills it), and the F2 rename (the
# inline editor opens for the active layer). Modeled on gui_magnet_check.sh
# (the drag-probe template). Requires the SANDBOX.md fix (/tmp/xkbfix,
# /tmp/xdotool) and a built binary (`cargo build --features mcp`).
# Usage: bash scripts/gui_layers_2026_12_15_check.sh <path-to-russet-binary>
set -u
BIN="$1"
LIB=/tmp/xkbfix/ext/usr/lib/x86_64-linux-gnu:/tmp/xdotool/ext/usr/lib/x86_64-linux-gnu
OUT=/tmp/layers_round_shots
XD=/tmp/xdotool/ext/usr/bin/xdotool
rm -rf "$OUT" && mkdir -p "$OUT"

pkill -x Xvfb 2>/dev/null; pkill -x russet 2>/dev/null; sleep 1

start_xvfb() {
  setsid Xvfb :99 -screen 0 "${1:-1280x900}x24" >/tmp/xvfb.log 2>&1 </dev/null &
  sleep 2
}

shot() { # shot <name>
  ffmpeg -y -loglevel error -f x11grab -video_size 1280x900 -i :99 -frames:v 1 "$OUT/$1.png"
}

run_russet() {
  DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1 LD_LIBRARY_PATH="$LIB" \
    setsid "$BIN" "$@" >/tmp/russet_run.log 2>&1 </dev/null &
  sleep 6
}

# --- 1. The corner cutters: a selected row on a 200x600 canvas (the
# miniature is 16x48, fully transparent layer 2 over the checker). The
# screenshot feeds the pixel checks below.
start_xvfb 1280x900
run_russet --canvas-size 200x600
shot 1_selected_row_corners
pkill -x russet; sleep 1

# --- 2. The height resize: grab the Layers window's TOP edge and drag it
# up. The window first opens 8 pt from the right edge, 36 pt above the
# bottom of a 900-tall screen: its title bar sits around y~800..830, the
# top edge ~y=660..700 (5.5-row list + toolbar + title). A drag from the
# top edge upward by ~150 pt must grow the window (the list fills it).
run_russet --canvas-size 200x600
shot 2_before_resize
# The window's top edge sits at y=628 on this screen (the title bar 629..661
# below it); the resize grab zone hugs that edge. A fresh app = ONE layer, so
# the window hugs its content (title + 1 row + toolbar) around y=628..830.
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" \
  mousemove 1100 628 sleep 0.3 mousedown 1 sleep 0.4 \
  mousemove 1100 590 sleep 0.3 mousemove 1100 520 sleep 0.3 \
  mousemove 1100 470 sleep 0.5 mouseup 1
sleep 2
shot 2_after_resize
pkill -x russet; sleep 1

# --- 3. F2 rename: the inline editor must appear in the active row. The
# key needs keyboard focus — without a window manager the X server reports
# focus window 1 (nothing), so `windowfocus` the app first (the SANDBOX.md
# pitfall; the raw `key` silently goes nowhere).
run_russet
WID=$(DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" search --name "Russet" | head -1)
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" windowfocus "$WID" 2>/dev/null
sleep 0.5
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" key F2
sleep 1.5
shot 3_f2_rename_editor
pkill -x russet
pkill -x Xvfb
echo "SHOTS READY in $OUT"; ls -la "$OUT"
