#!/usr/bin/env python3
"""Testhilfe (Linux/X11): klickt oder tippt im Fenster „SE Designer“ und macht ein Bildschirmfoto.

Ohne Zusatzpakete: nutzt libX11/libXtst über ctypes, `wmctrl` + `xwininfo` für die Fensterlage und `import`
(ImageMagick) für das Bild.

Aufruf (Koordinaten relativ zur linken oberen Fensterecke):
  tools/x11-klick.py [maus X Y] [rechts X Y] klick X Y [klick X Y …] [text "abc"] [taste Return|ctrl+z] [rad X Y N] [warte 0.5] [bild datei.png]
"""
import ctypes
import ctypes.util
import os
import subprocess
import sys
import time

TITLE = "SE Designer"

x11 = ctypes.CDLL(ctypes.util.find_library("X11"))
xtst = ctypes.CDLL(ctypes.util.find_library("Xtst"))
x11.XOpenDisplay.restype = ctypes.c_void_p
x11.XKeysymToKeycode.argtypes = [ctypes.c_void_p, ctypes.c_ulong]
x11.XStringToKeysym.restype = ctypes.c_ulong
x11.XStringToKeysym.argtypes = [ctypes.c_char_p]
xtst.XTestFakeMotionEvent.argtypes = [ctypes.c_void_p, ctypes.c_int, ctypes.c_int, ctypes.c_int, ctypes.c_ulong]
xtst.XTestFakeButtonEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]
xtst.XTestFakeKeyEvent.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int, ctypes.c_ulong]
x11.XFlush.argtypes = [ctypes.c_void_p]
dpy = x11.XOpenDisplay(None)


def window():
    """Fenster-ID und linke obere Ecke des Inhalts (ohne Titelleiste, laut xwininfo).
    Mit SE_WIN=<ID> (aus `wmctrl -l`) wird genau dieses Fenster genommen, z. B. wenn zwei Instanzen laufen."""
    if os.environ.get("SE_WIN"):
        wid = os.environ["SE_WIN"]
        info = subprocess.check_output(["xwininfo", "-id", wid], text=True)
        pos = {k.strip(): int(v) for k, v in (l.split(":") for l in info.splitlines() if "Absolute upper-left" in l)}
        return wid, pos["Absolute upper-left X"], pos["Absolute upper-left Y"]
    for line in subprocess.check_output(["wmctrl", "-l"], text=True).splitlines():
        parts = line.split(None, 3)
        if len(parts) == 4 and TITLE in parts[3]:
            info = subprocess.check_output(["xwininfo", "-id", parts[0]], text=True)
            pos = {k.strip(): int(v) for k, v in (l.split(":") for l in info.splitlines() if "Absolute upper-left" in l)}
            return parts[0], pos["Absolute upper-left X"], pos["Absolute upper-left Y"]
    sys.exit(f"Fenster „{TITLE}“ nicht gefunden")


def move(x, y):
    _, wx, wy = window()
    xtst.XTestFakeMotionEvent(dpy, -1, wx + x, wy + y, 0)
    x11.XFlush(dpy)
    time.sleep(0.05)


def click(x, y, button=1):
    move(x, y)
    xtst.XTestFakeButtonEvent(dpy, button, 1, 0)
    xtst.XTestFakeButtonEvent(dpy, button, 0, 0)
    x11.XFlush(dpy)


MODS = {"ctrl": "Control_L", "shift": "Shift_L", "alt": "Alt_L"}


def keycode(name):
    return x11.XKeysymToKeycode(dpy, x11.XStringToKeysym(name.encode()))


def key(name, shift=False):
    """Taste drücken; Kombinationen wie „ctrl+z“ oder „ctrl+shift+z“ sind erlaubt."""
    parts = name.split("+")
    mods = [MODS[p] for p in parts[:-1]] + (["Shift_L"] if shift else [])
    for m in mods:
        xtst.XTestFakeKeyEvent(dpy, keycode(m), 1, 0)
    code = keycode(parts[-1])
    xtst.XTestFakeKeyEvent(dpy, code, 1, 0)
    xtst.XTestFakeKeyEvent(dpy, code, 0, 0)
    for m in reversed(mods):
        xtst.XTestFakeKeyEvent(dpy, keycode(m), 0, 0)
    x11.XFlush(dpy)
    time.sleep(0.02)


x11.XKeycodeToKeysym.restype = ctypes.c_ulong
x11.XKeycodeToKeysym.argtypes = [ctypes.c_void_p, ctypes.c_uint, ctypes.c_int]
# Sonderzeichen → Keysym-Name; ob Umschalt nötig ist, hängt vom Tastaturlayout ab (z. B. „/“ = Umschalt+7 auf DE)
SYMBOLS = {"/": "slash", "-": "minus", ".": "period", "_": "underscore", ":": "colon", "(": "parenleft", ")": "parenright"}


def symbol(ch):
    name = SYMBOLS.get(ch)
    if not name:
        raise SystemExit(f"Zeichen nicht unterstützt: {ch!r}")
    sym = x11.XStringToKeysym(name.encode())
    code = x11.XKeysymToKeycode(dpy, sym)
    shift = x11.XKeycodeToKeysym(dpy, code, 0) != sym
    key(name, shift=shift)


def text(s):
    for ch in s:
        if ch == " ":
            key("space")
        elif ch.isascii() and ch.isalnum():
            key(ch.lower() if ch.isalpha() else ch, shift=ch.isupper())
        else:
            symbol(ch)


def shot(path):
    wid, _, _ = window()
    subprocess.run(["import", "-window", wid, path], check=True)


args = sys.argv[1:]
i = 0
while i < len(args):
    cmd = args[i]
    if cmd == "maus":
        move(int(args[i + 1]), int(args[i + 2]))
        i += 3
    elif cmd == "rechts":
        click(int(args[i + 1]), int(args[i + 2]), button=3)
        i += 3
    elif cmd == "rad":
        # rad X Y N: N Rasten scrollen (positiv = nach unten)
        n = int(args[i + 3])
        for _ in range(abs(n)):
            click(int(args[i + 1]), int(args[i + 2]), button=5 if n > 0 else 4)
        i += 4
    elif cmd == "klick":
        click(int(args[i + 1]), int(args[i + 2]))
        i += 3
    elif cmd == "text":
        text(args[i + 1])
        i += 2
    elif cmd == "taste":
        key(args[i + 1])
        i += 2
    elif cmd == "warte":
        time.sleep(float(args[i + 1]))
        i += 2
    elif cmd == "bild":
        shot(args[i + 1])
        i += 2
    else:
        sys.exit(f"unbekannt: {cmd}")
    time.sleep(0.3)
