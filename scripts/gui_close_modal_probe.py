#!/usr/bin/env python3
"""The close-modal GUI probe (owner request 2026-12-28).

Launches the REAL mcp binary under Xvfb (inherited DISPLAY) and drives the
app's own File > Exit item with xdotool — the one real-input close path a
raw Xvfb offers (no window manager, so the title bar's X does not exist and
Alt+F4 belongs to the missing WM; the headless unit tests cover the
platform Close event itself). Two phases:

  A. a CLEAN document — File > Exit quits the app with NO dialog;
  B. a DIRTY document (an MCP add_stroke first) — File > Exit opens the
     "Unsaved Changes" dialog ("Discard them and close?"), the process
     STAYS ALIVE; Cancel keeps the app open; File > Exit again + OK quits.

Grabs one x11grab frame per state into $RUSSET_PROBE_OUT (default
/tmp/close_probe_shots). Requires the SANDBOX.md fix (/tmp/xkbfix +
/tmp/xdotool). Modeled on gui_merge_archive_probe.py.

Usage: python3 scripts/gui_close_modal_probe.py <path-to-russet-binary>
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
OUT = os.environ.get("RUSSET_PROBE_OUT", "/tmp/close_probe_shots")
SCREEN = "1280x900"

# Coordinates on the PINNED window (windowmove 0 0), measured off the
# probe frames: the File menu sits first in the 28-pt strip, the Exit
# item is the File dropdown's LAST row (y 134..148), and the dialog
# centers on the main window with Cancel left of the rightmost OK.
FILE_MENU = (24, 14)
EXIT_ITEM = (40, 141)
CANCEL = (734, 476)
OK = (786, 476)

os.environ.setdefault("DISPLAY", ":99")
os.environ["LIBGL_ALWAYS_SOFTWARE"] = "1"
os.environ["LD_LIBRARY_PATH"] = LIB


def shot(name):
    subprocess.run(
        ["ffmpeg", "-y", "-loglevel", "error", "-f", "x11grab",
         "-video_size", SCREEN, "-i", os.environ["DISPLAY"],
         "-frames:v", "1", f"{OUT}/{name}.png"],
        check=True,
    )


def click(x, y):
    subprocess.run([XD, "mousemove", str(x), str(y), "sleep", "0.2",
                    "click", "1"], check=True)
    time.sleep(1)


def park():
    # The raw X root cursor is a bold dark X painted INTO the frame at the
    # pointer's spot (the drag-probe template's pitfall) — park it in the
    # corner, OUT of the dialog's center box, before any detection shot.
    subprocess.run([XD, "mousemove", "5", "795"], check=True)
    time.sleep(0.3)


def click_exit():
    click(*FILE_MENU)
    click(*EXIT_ITEM)
    time.sleep(1)


def alive(proc):
    return proc.poll() is None


def launch():
    return subprocess.Popen(
        [BIN],
        stdin=subprocess.PIPE, stdout=subprocess.PIPE,
        stderr=subprocess.DEVNULL, text=True, bufsize=1,
        env={**os.environ},
    )


def pin_window():
    # The app takes a few seconds to boot under software GL — poll, don't
    # sleep-and-hope (the first probe run raced the boot). The focus call
    # can also lose an X-protocol race right after a fresh window maps,
    # so the WHOLE pin retries until every call succeeds.
    for _ in range(20):
        wid = subprocess.run(
            [XD, "search", "--name", "Russet"], capture_output=True, text=True,
        ).stdout.strip().splitlines()
        if wid:
            ok = subprocess.run([XD, "windowmove", wid[0], "0", "0"]).returncode == 0
            ok = ok and subprocess.run(
                [XD, "windowsize", wid[0], "1280", "900"]).returncode == 0
            time.sleep(0.5)
            ok = ok and subprocess.run([XD, "windowfocus", wid[0]]).returncode == 0
            if ok:
                time.sleep(1)
                return
        time.sleep(0.5)
    raise AssertionError("the russet window did not appear / never pinned")


def dark_pixels_in_center(name):
    """Dark-pixel count in the dialog's landing zone (the canvas's white
    center before the dialog; the dialog's text/title/buttons after)."""
    from PIL import Image
    img = Image.open(f"{OUT}/{name}.png").convert("L")
    box = img.crop((480, 340, 800, 560))
    return sum(1 for p in box.getdata() if p < 100)


subprocess.run(["mkdir", "-p", OUT], check=True)
subprocess.run(["pkill", "-x", "Xvfb"], check=False)
subprocess.run(["pkill", "-x", "russet"], check=False)
time.sleep(1)
subprocess.Popen(
    ["setsid", "Xvfb", ":99", "-screen", "0", SCREEN + "x24"],
    stdout=open("/tmp/xvfb.log", "w"), stderr=subprocess.STDOUT,
    stdin=subprocess.DEVNULL,
)
time.sleep(2)

# --- Phase A: the CLEAN close quits with no dialog ---------------------
proc = launch()
pin_window()
shot("a1_clean_start")
click_exit()
shot("a2_after_exit_click")
time.sleep(1)
assert not alive(proc), (
    "the clean close must quit the app (the process is still alive)"
)
print("ok - A: the clean close quits with no dialog")

# --- Phase B: the DIRTY close asks, Cancel keeps, OK quits -------------
# ONE instance only: the Russet MCP client IS the app process (a separate
# plain launch would put a SECOND window on the screen and the clicks
# would land on whichever window is topmost — the first probe round's
# doubled-frames bug).
d = Russet(BIN)
proc = d.proc
pin_window()
d.tool("add_stroke", {"points": [[80, 100], [520, 140]], "color": "#e02020"})
park()
shot("b1_dirty_start")
before = dark_pixels_in_center("b1_dirty_start")
click_exit()
shot("b2_close_dialog")
after = dark_pixels_in_center("b2_close_dialog")
assert alive(proc), (
    "the dirty close must ASK — the process died instead (no gate)"
)
assert after > before + 80, (
    f"the Unsaved Changes dialog must appear in the center (dark px "
    f"{before} -> {after})"
)
print(f"ok - B1: the dirty close opens the dialog ({before} -> {after} dark px)")

# Cancel: the dismissive button sits LEFT of the rightmost OK.
click(*CANCEL)
time.sleep(1)
park()
shot("b3_after_cancel")
assert alive(proc), "Cancel must keep the app open"
gone = dark_pixels_in_center("b3_after_cancel")
assert gone < before + 40, (
    f"the dialog must CLOSE on Cancel (dark px after cancel: {gone})"
)
shot("b4_after_cancel_settled")
print(f"ok - B2: Cancel closes the dialog and keeps the app open ({gone} dark px)")

# The dialog is gone; a second Exit rides the gate again.
click_exit()
shot("b5_dialog_again")
time.sleep(1)
assert alive(proc), "the second dirty close must ask again"
after_again = dark_pixels_in_center("b5_dialog_again")
assert after_again > before + 80, (
    f"the dialog must be open again for the second close (dark px {after_again})"
)
print("ok - B3: the second close asks again")

# OK (the rightmost button) confirms: the app quits for real.
click(*OK)
time.sleep(2)
shot("b6_after_ok")
assert not alive(proc), (
    "OK on the close dialog must quit the app (the process is still alive)"
)
print("ok - B4: OK quits the app")

subprocess.run(["pkill", "-x", "Xvfb"], check=False)
print("PROBE OK: the close modal gates every close path")
