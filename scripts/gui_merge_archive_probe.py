#!/usr/bin/env python3
"""The merge-down + archive GUI probe (owner request 2026-12-28).

Launches the REAL binary under Xvfb (inherited DISPLAY), paints a thick
red band on the ACTIVE top layer through the MCP tools, then xdotool-
clicks the Layers window's new toolbar — Merge, Archive (N), the archived
row, Restore, Back — grabbing one x11grab frame per state into
$RUSSET_PROBE_OUT (default /tmp/merge_probe_shots). Asserts the stack
shapes through MCP get_layers between the clicks and prints PROBE OK when
the whole merge -> archive -> restore loop landed. The frames are the
eyeball material (the selected row's fill, the disabled/enabled toolbar
buttons, the thumbnails' ink).

Requires the SANDBOX.md fix (/tmp/xkbfix + /tmp/xdotool) and an
mcp-feature binary (the MCP pipe is the app's lifeline — the process dies
when the script exits). The click coordinates assume the 1280x900 screen
and the Layers window's FIRST-open position (deterministic per §3.11); a
different screen size needs re-measuring (grab a frame and read the
toolbar's buttons off it). Modeled on the gui_layers_2026_12_15_check.sh
probe round.

Usage: python3 scripts/gui_merge_archive_probe.py <path-to-russet-binary>
"""
import os
import subprocess
import sys
import time

sys.dont_write_bytecode = True
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
from mcp_smoke import Russet  # noqa: E402

BIN = sys.argv[1] if len(sys.argv) > 1 else "./target/debug/russet"
LIB = "/tmp/xkbfix/ext/usr/lib/x86_64-linux-gnu:/tmp/xdotool/ext/usr/lib/x86_64-linux-gnu"
XD = "/tmp/xdotool/ext/usr/bin/xdotool"
OUT = os.environ.get("RUSSET_PROBE_OUT", "/tmp/merge_probe_shots")

# Toolbar coordinates measured off the first frame (the window's
# first-open geometry on the 1280x900 screen is deterministic).
MERGE = (1065, 734)
ARCHIVE = (989, 757)  # the layer view's Archive (N) button
BACK = (980, 757)  # the archive view's Back button
RESTORE = (1040, 757)  # the archive view's Restore button
ROW_FIRST = (1050, 700)  # the archive view's first (newest) row — the
# window HUGS its content, so the archive list sits lower than the layer
# list's rows.

os.environ.setdefault("DISPLAY", ":99")
os.environ["LIBGL_ALWAYS_SOFTWARE"] = "1"
os.environ["LD_LIBRARY_PATH"] = LIB

subprocess.run(["mkdir", "-p", OUT], check=True)
subprocess.run(["pkill", "-x", "Xvfb"], check=False)
subprocess.run(["pkill", "-x", "russet"], check=False)
time.sleep(1)
subprocess.Popen(
    ["setsid", "Xvfb", ":99", "-screen", "0", "1280x900x24"],
    stdout=open("/tmp/xvfb.log", "w"), stderr=subprocess.STDOUT,
    stdin=subprocess.DEVNULL,
)
time.sleep(2)

d = Russet(BIN)
layers = d.tool("get_layers")["layers"]
assert len(layers) == 2, f"the fresh document starts at two layers (got {len(layers)})"

# A THICK red band on the ACTIVE top layer (index 1): parallel strokes
# read through the 64x48 box-average thumbnail, one 1 px line would not.
d.tool("set_active_layer", {"index": 1})
for y in range(100, 146, 4):
    d.tool("add_stroke", {"points": [[80, y], [520, y]], "color": "#e02020"})


def shot(name):
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "x11grab",
         "-video_size", "1280x900", "-i", os.environ["DISPLAY"],
         "-frames:v", "1", f"{OUT}/{name}.png"],
        check=True,
    )


def click(x, y):
    subprocess.run([XD, "mousemove", str(x), str(y), "sleep", "0.2",
                    "click", "1"], check=True)
    time.sleep(1)


def names():
    return [l["name"] for l in d.tool("get_layers")["layers"]]


shot("1_layer_list")
assert names() == ["Background", "Layer 1"], names()

# --- the MERGE: the active Layer 1 blends into the Background ---
click(*MERGE)
time.sleep(1)
shot("2_after_merge")
layers = d.tool("get_layers")["layers"]
assert len(layers) == 1, f"the upper layer left the stack (got {len(layers)})"
assert layers[0]["name"] == "Background", layers

# --- the ARCHIVE view ---
click(*ARCHIVE)
time.sleep(1)
shot("3_archive_view")

# --- select the archived row, then RESTORE it ---
click(*ROW_FIRST)
time.sleep(1)
shot("4_archive_row_selected")
click(*RESTORE)
time.sleep(1)
shot("5_after_restore")
assert len(d.tool("get_layers")["layers"]) == 2, "the layer returned to the stack"

# --- Back to the layer list: the restored Layer 1 sits on top ---
click(*BACK)
time.sleep(1)
shot("6_back_to_layers")
layers = d.tool("get_layers")["layers"]
assert len(layers) == 2, f"the layer returned to the stack (got {len(layers)})"
assert layers[-1]["name"] == "Layer 1", layers
assert names() == ["Background", "Layer 1"], names()

print("PROBE OK: merge -> archive -> restore all landed")
