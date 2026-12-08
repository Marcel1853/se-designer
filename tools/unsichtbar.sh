#!/usr/bin/env bash
# Befehl auf einem unsichtbaren Bildschirm ausführen (Xvfb + metacity): Oberflächentests laufen, ohne Fenster auf
# Marcels Bildschirm zu legen – auch wenn niemand angemeldet ist oder gerade gespielt wird.
#
# Aufruf: tools/unsichtbar.sh <befehl> [argumente …]
#   z. B. tools/unsichtbar.sh tools/ui-test.py tools/ui-abläufe/pipette.txt
# Bequemer: tools/ui-test.py … --unsichtbar bzw. tools/test-all.sh --app --ui --unsichtbar
#
# Die App rechnet die Grafik dort ohne Grafikkarte (LIBGL_ALWAYS_SOFTWARE; ohne Anmeldung fehlt das Recht auf
# /dev/dri) und bekommt einen eigenen Sitzungsbus (dbus-run-session), sonst öffnet WebKit kein Fenster.
# Beendet werden danach nur die hier gestarteten Prozesse.
set -u
for p in Xvfb metacity dbus-run-session; do
  command -v "$p" >/dev/null || { echo "braucht $p (Paket xvfb bzw. metacity)" >&2; exit 2; }
done
[ $# -gt 0 ] || { echo "Aufruf: tools/unsichtbar.sh <befehl> [argumente …]" >&2; exit 2; }

# freie Bildschirmnummer ab :99
n=99
while [ -e "/tmp/.X11-unix/X$n" ] || [ -e "/tmp/.X$n-lock" ]; do n=$((n + 1)); done
Xvfb ":$n" -screen 0 1600x1000x24 -nolisten tcp >/dev/null 2>&1 &
xvfb=$!
for _ in $(seq 50); do [ -e "/tmp/.X11-unix/X$n" ] && break; sleep 0.1; done
[ -e "/tmp/.X11-unix/X$n" ] || { echo "Xvfb :$n startet nicht" >&2; kill "$xvfb" 2>/dev/null; exit 2; }

export DISPLAY=":$n" WEBKIT_DISABLE_DMABUF_RENDERER=1 LIBGL_ALWAYS_SOFTWARE=1 SE_UNSICHTBAR=1
metacity >/dev/null 2>&1 &
wm=$!
sleep 1

dbus-run-session -- "$@" 2> >(grep -v -E "portal|dbus-daemon|SpiRegistry|fusermount3|fuse init|X connection to|MESA|bus can.t be made|^$" >&2)
rc=$?
kill "$wm" "$xvfb" 2>/dev/null
wait "$wm" "$xvfb" 2>/dev/null
exit $rc
