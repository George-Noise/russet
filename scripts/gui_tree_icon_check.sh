#!/usr/bin/env bash
# The HISTORY-TREE ROW probe (owner request 2026-11-21: the pencil,
# brush and eraser rows draw the TOOL'S ICON from the small second atlas
# at 16 pt — the size pass grew it from the first 12 pt — and every row
# drops the node id; the eraser row paints NO color chip: it erases, it
# does not paint). The 2026-12-03 pass extends the set by the owner's
# five: the FILL, LINE and TEXT rows draw their tools' emblems and the
# SHAPE rows draw the DRAWN KIND's square/circle preview — so the probe
# now also replays a fill click (hotkey F), a line drag (L), a Shape
# rectangle drag (U), the panel's Ellipse kind click + a second drag and
# a Text commit (T, typed, Enter), then measures PIXEL EVIDENCE on the
# SAME binary:
#   - the tree rendered (the branch rails' GitHub-graph blue is present),
#   - the pencil/brush ICONS are drawn in the rows (their emblems'
#     warm-gold body pixels — the hue window is calibrated wide and the
#     threshold low; nothing else on the screen's right side is warm-gold:
#     the rails are blue/green/purple, the row text light gray, the swatch
#     black, the canvas white with black strokes — the Tools window's own
#     yellow pencil button sits far left, out of the x >= 900 scan),
#   - the eraser ICON is drawn (the pink eraser body — r>200 with b>g, a
#     hue nothing else in the scan region has),
#   - the FILL icon is drawn (the liquid's soft blue 95/168/220 — the
#     rail blue is 76/141/255, outside the green window; the pipette's
#     identical stripe sits in the Tools window, far left),
#   - the SHAPE previews are drawn (the kind buttons' gray-160 fill mass,
#     neutral r=g=b — one square row + one circle row),
#   - the LINE and TEXT icons are drawn (the fixed ink gray-64 strokes,
#     r=g=b; the row text's light gray and the canvas's pure black are
#     outside the window).
# The which-kind mapping (Rectangle -> square, Ellipse -> circle) is
# pinned by the headless tests (paint/tests.rs row_icon + the atlas
# pair test); the probe is the end-to-end rendering evidence.
# The chipless eraser row, the tightened icon↔chip gap (ICON_CHIP_GAP
# 6 pt) and the node id's absence are code-level facts (paint/tests.rs)
# plus the human pass — no pixel assertion could be cheaper than looking.
# Requires the SANDBOX.md fix (/tmp/xkbfix, /tmp/xdotool) and a built
# binary. Exit 0 = all assertions pass.
# Usage: bash scripts/gui_tree_icon_check.sh <path-to-russet-binary> [extra launch args...]
#       e.g. `... target/debug/russet --atlas-test` — the atlas diagnostic's
#       speckle rings mark every icon picture's exact edge, which is how the
#       size pass of 2026-11-21 (12 pt → 16 pt) was judged.
set -u
BIN="$1"
shift 2>/dev/null || true
LIB=/tmp/xkbfix/ext/usr/lib/x86_64-linux-gnu:/tmp/xdotool/ext/usr/lib/x86_64-linux-gnu
XD=/tmp/xdotool/ext/usr/bin/xdotool
OUT=/tmp/tree_icon_shots
rm -rf "$OUT" && mkdir -p "$OUT"

pkill -x Xvfb 2>/dev/null; pkill -x russet 2>/dev/null; sleep 1

setsid Xvfb :99 -screen 0 1280x800x24 >/tmp/xvfb.log 2>&1 </dev/null &
sleep 2
DISPLAY=:99 LIBGL_ALWAYS_SOFTWARE=1 LD_LIBRARY_PATH="$LIB" \
  setsid "$BIN" "$@" >/tmp/russet_run.log 2>&1 </dev/null &
sleep 8

# Raw Xvfb has NO window manager — focus the window explicitly (the drag
# template's fix; the canvas drag needs the key/pointer stream delivered).
WID="$(DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" search --name "Russet" | head -1)"
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" windowfocus "$WID"
sleep 0.5

shot() { # shot <name>
  ffmpeg -y -loglevel error -f x11grab -video_size 1280x800 -i :99 -frames:v 1 "$OUT/$1.png"
}

shot 1_tree_fresh_start_row

# Two pencil strokes on the canvas (the default tool IS the pencil): each
# drag records ONE pencil node — the tree gains two pencil rows under the
# Start root. Both drags stay well clear of the tree window (x >= 1032).
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove 300 300 mousedown 1
for t in 1 2 3 4 5 6 7 8; do
  DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove $((300 + t * 15)) $((300 + t * 5)) sleep 0.05
done
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mouseup 1
sleep 1
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove 500 420 mousedown 1
for t in 1 2 3 4 5 6 7 8; do
  DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove $((500 + t * 12)) $((420 - t * 6)) sleep 0.05
done
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mouseup 1
sleep 1

# The brush stroke (hotkey B — input.rs) records a brush row with its
# icon; the eraser stroke (hotkey E) crosses the FIRST pencil line (the
# erase visibly changes pixels, so the node is certain) — its row draws
# the eraser icon and NO color chip. All drags stay clear of the tree
# window (x >= 900).
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" key b
sleep 0.5
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove 650 300 mousedown 1
for t in 1 2 3 4 5 6; do
  DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove $((650 + t * 14)) $((300 + t * 4)) sleep 0.05
done
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mouseup 1
sleep 1
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" key e
sleep 0.5
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove 340 300 mousedown 1
for t in 1 2 3 4 5 6 7 8; do
  DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove $((340 + t * 11)) $((300 + t * 11)) sleep 0.05
done
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mouseup 1
sleep 1

shot 2_tree_after_pencil_brush_eraser

# --- the 2026-12-03 five ---
# The FILL click (hotkey F): one click on the plain white band floods it
# with the primary (black) and records the fill row — its icon carries the
# liquid's soft blue. The click point stays on untouched white, clear of
# every earlier stroke.
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" key f
sleep 0.5
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove 500 500 click 1
sleep 1

# The LINE drag (hotkey L): a straight drag records the line row — its
# icon is the ink S-curve.
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" key l
sleep 0.5
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove 300 500 mousedown 1
for t in 1 2 3 4 5; do
  DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove $((300 + t * 20)) $((500 + t * 10)) sleep 0.05
done
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mouseup 1
sleep 1

# The SHAPE rectangle drag (hotkey U — the startup kind IS Rectangle):
# records the shape row that draws the SQUARE preview.
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" key u
sleep 0.5
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove 500 500 mousedown 1
for t in 1 2 3 4 5; do
  DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove $((500 + t * 24)) $((500 + t * 12)) sleep 0.05
done
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mouseup 1
sleep 1

# The panel scan (the same blob scan the diameter probe uses): with the
# Shape tool active the magnetized panel shows the 2/3/3 row sequence
# (kind / mode / placement); the KIND row's second cell is the Ellipse
# button. A click switches the kind, the next drag records the shape row
# that draws the CIRCLE preview.
shot 3_shape_panel_rect_kind
SCAN_OUT="$(python3 - "$OUT/3_shape_panel_rect_kind.png" <<'PYEOF'
import sys
from PIL import Image

path = sys.argv[1]

def squares(path):
    im = Image.open(path).convert("L")
    w, h = im.size
    px = im.load()
    mask = [[1 if px[x, y] > 100 else 0 for x in range(w)] for y in range(h)]
    seen = [[0] * w for _ in range(h)]
    blobs = []
    for y0 in range(h):
        for x0 in range(w):
            if mask[y0][x0] and not seen[y0][x0]:
                stack = [(x0, y0)]
                seen[y0][x0] = 1
                xs = [x0]; ys = [y0]
                while stack:
                    x, y = stack.pop()
                    for dx, dy in ((1, 0), (-1, 0), (0, 1), (0, -1)):
                        nx, ny = x + dx, y + dy
                        if 0 <= nx < w and 0 <= ny < h and mask[ny][nx] and not seen[ny][nx]:
                            seen[ny][nx] = 1
                            stack.append((nx, ny))
                            xs.append(nx); ys.append(ny)
                bw = max(xs) - min(xs) + 1
                bh = max(ys) - min(ys) + 1
                if 8 <= bw <= 34 and 8 <= bh <= 34 and len(xs) >= 60:
                    blobs.append((min(xs), min(ys), bw, bh))

    def center(b):
        return (b[0] + b[2] / 2, b[1] + b[3] / 2)

    cells = []
    for b in sorted(blobs, key=center):
        cx, cy = center(b)
        for cell in cells:
            ex, ey = center(cell["bbox"])
            if abs(ex - cx) <= 8 and abs(ey - cy) <= 8:
                x0 = min(cell["bbox"][0], b[0]); y0 = min(cell["bbox"][1], b[1])
                x1 = max(cell["bbox"][0] + cell["bbox"][2], b[0] + b[2])
                y1 = max(cell["bbox"][1] + cell["bbox"][3], b[1] + b[3])
                cell["bbox"] = (x0, y0, x1 - x0, y1 - y0)
                break
        else:
            cells.append({"bbox": b})
    return [c["bbox"] for c in cells
            if 25 <= c["bbox"][2] <= 31 and 25 <= c["bbox"][3] <= 31]

def rows(blobs):
    out = []
    for b in sorted(blobs, key=lambda s: (s[1], s[0])):
        if out and abs(out[-1][0][1] - b[1]) <= 5:
            out[-1].append(b)
        else:
            out.append([b])
    return sorted(out, key=lambda r: r[0][1])

all_rows = rows(squares(path))
counts = [len(r) for r in all_rows]
print(f"rows: {counts}", file=sys.stderr)
idx = None
for i in range(len(counts) - 2):
    if counts[i:i + 3] == [2, 3, 3]:
        idx = i
        break
if idx is None:
    print("SCAN FAIL: no 2/3/3 Shape-panel row sequence", file=sys.stderr)
    sys.exit(1)
kind_row = sorted(all_rows[idx], key=lambda s: s[0])
ex, ey = kind_row[1][0] + kind_row[1][2] / 2, kind_row[1][1] + kind_row[1][3] / 2
print(f"Ellipse kind button center: ({ex:.0f},{ey:.0f})", file=sys.stderr)
print(f"{ex:.0f} {ey:.0f}")
PYEOF
)" || { echo "PROBE FAIL: the Shape panel scan"; exit 1; }
ELLIPSE_XY="$(printf '%s\n' "$SCAN_OUT" | awk '{print $1, $2}')"
echo "Ellipse kind button at ($ELLIPSE_XY)"
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove $ELLIPSE_XY click 1
sleep 1

# The ellipse drag (the Shape tool is still active, the kind is Ellipse
# now): records the shape row that draws the CIRCLE preview.
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove 700 500 mousedown 1
for t in 1 2 3 4 5; do
  DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove $((700 + t * 20)) $((500 + t * 8)) sleep 0.05
done
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mouseup 1
sleep 1

# The TEXT commit (hotkey T): the canvas click opens the entry window (the
# field takes focus), typing fills the buffer, Enter places the text and
# records the text row — its icon is the ink T + t pair.
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" key t
sleep 0.5
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" mousemove 350 600 click 1
sleep 0.5
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" type "Hi"
sleep 0.5
DISPLAY=:99 LD_LIBRARY_PATH="$LIB" "$XD" key Return
sleep 1

shot 4_tree_after_all_five
pkill -x russet
pkill -x Xvfb

python3 - "$OUT" <<'PYEOF'
import sys
from PIL import Image

out = sys.argv[1]

def counts(path, x0=900, x1=1280, y0=0, y1=400):
    im = Image.open(path).convert("RGB")
    w, h = im.size
    px = im.load()
    blue = yellow = pink = fill_blue = gray160 = ink64 = 0
    for y in range(y0, min(y1, h)):
        for x in range(x0, min(x1, w)):
            r, g, b = px[x, y]
            if abs(r - 0x4C) < 36 and abs(g - 0x8D) < 36 and abs(b - 0xFF) < 36:
                blue += 1
            elif r > 150 and g > 100 and b < 150 and r > b + 60 and g > b + 30:
                yellow += 1
            elif r > 200 and 120 < g < 210 and b > 150 and b > g:
                pink += 1
            elif 70 <= r <= 105 and 130 <= g <= 180 and 170 <= b <= 235:
                fill_blue += 1
            elif abs(r - 160) <= 10 and abs(g - r) <= 4 and abs(b - r) <= 4:
                gray160 += 1
            elif abs(r - 64) <= 10 and abs(g - r) <= 4 and abs(b - r) <= 4:
                ink64 += 1
    return blue, yellow, pink, fill_blue, gray160, ink64

blue, yellow, pink = counts(f"{out}/2_tree_after_pencil_brush_eraser.png")[:3]
print(f"blue={blue} yellow={yellow} pink={pink}")
assert blue > 20, "the branch rails did not render (no GitHub-graph blue)"
assert yellow >= 6, "no pencil/brush-icon gold in the tree rows — the small atlas did not draw"
assert pink >= 3, "no eraser-icon pink in the tree rows — the eraser icon did not draw"
print(
    "PASS(2026-11-21 set): the pencil/brush rows carry their icons (warm-gold), the "
    "eraser row its pink emblem, and the rails render"
)

# The 2026-12-03 assertions scan the tree rows' ICON COLUMN (the row icons
# sit at x ~984-1000 on the 1280x800 Xvfb screen; the wider right side
# carries large gray-64 surfaces — other windows' fills — that would swamp
# the ink count). The liquid window covers BOTH band halves (the light
# 95/168/220 and the shadow 76/136/180); the rail blue (76/141/255) leaves
# the blue window and is consumed by the first branch anyway.
*_, fill_blue, gray160, ink64 = counts(f"{out}/4_tree_after_all_five.png", 980, 1006, 100, 330)
print(f"fill_blue={fill_blue} gray160={gray160} ink64={ink64}")
assert fill_blue >= 10, "no liquid blue in the fill row — the fill icon did not draw"
assert gray160 >= 100, (
    "no gray-160 preview mass in the shape rows — the square/circle previews did not draw"
)
assert ink64 >= 80, "no ink-64 strokes in the rows — the line/text icons did not draw"
print(
    "PROBE PASS: the 2026-12-03 rows draw their pictures too — the fill's liquid "
    "blue, the shape rows' gray square/circle previews, the line/text ink strokes"
)
PYEOF
