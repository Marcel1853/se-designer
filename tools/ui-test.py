#!/usr/bin/env python3
"""Oberflächentest mit einem Aufruf: startet Vite und die App im Testmodus, spielt einen Ablauf ab, gibt die
Textauszüge aus, macht auf Wunsch verkleinerte Fotos und beendet danach alles wieder.

Aufruf:
  tools/ui-test.py <ablauf.txt> [--aus ORDNER] [--behalten] [--bauen] [--unsichtbar]
  tools/ui-test.py -c "klick Editor" -c "dump" [...]

Ablaufzeilen: alle Befehle aus ui/src/testing.ts (klick, wahl, feld, taste, bis, warte, zeige, dump) und
zusätzlich hier im Skript:
  foto <name> [prozent]   Bildschirmfoto nur dieses App-Fensters, verkleinert (Standard 50 %), nach ORDNER/<name>.png
  # …                     Kommentar

Ausgabe: je Befehl eine Zeile ok/fehler, Inhalte von dump-Dateien, Pfade der Fotos. Exit 1 bei Fehlern.
Läuft schon eine fremde Instanz (Port 5173 belegt), bricht das Skript ab, statt sie zu stören.
--unsichtbar: auf einem unsichtbaren Bildschirm (tools/unsichtbar.sh: Xvfb + metacity), z. B. wenn niemand angemeldet
ist oder Marcel spielt. Ohne Grafikkarte ist die App langsamer, deshalb wartet jeder Schritt dann bis zu 3 Minuten.
"""
import argparse
import os
import shutil
import signal
import socket
import subprocess
import sys
import tempfile
import time

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
APP = os.path.join(ROOT, "target", "debug", "se-designer")


def port_busy(port=5173):
    with socket.socket() as s:
        return s.connect_ex(("127.0.0.1", port)) == 0


def wait(cond, timeout, what):
    end = time.time() + timeout
    while time.time() < end:
        if cond():
            return
        time.sleep(0.2)
    raise SystemExit(f"Zeitüberschreitung: {what}")


def window_of(pid):
    out = subprocess.run(["wmctrl", "-lp"], capture_output=True, text=True).stdout
    for line in out.splitlines():
        parts = line.split(None, 4)
        if len(parts) >= 3 and parts[2] == str(pid):
            return parts[0]
    return None


def main():
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("ablauf", nargs="?")
    ap.add_argument("-c", action="append", default=[], help="einzelne Ablaufzeile")
    ap.add_argument("--aus", help="Ordner für Ergebnisse und Fotos (Standard: neuer Temp-Ordner)")
    ap.add_argument("--behalten", action="store_true", help="App und Vite danach nicht beenden")
    ap.add_argument("--bauen", action="store_true", help="vorher cargo build -p se-designer")
    ap.add_argument("--unsichtbar", action="store_true", help="auf einem unsichtbaren Bildschirm (tools/unsichtbar.sh)")
    ap.add_argument("--sitzung", action="store_true", help="Arbeitsstand des letzten Laufs in <aus>/sitzung behalten (Neustart prüfen)")
    a = ap.parse_args()

    lines = []
    if a.ablauf:
        with open(a.ablauf, encoding="utf-8") as f:
            lines += f.read().splitlines()
    lines += a.c
    lines = [l.strip() for l in lines if l.strip() and not l.strip().startswith("#")]
    if not lines:
        ap.error("kein Ablauf")

    out = a.aus or tempfile.mkdtemp(prefix="se-ui-test-")
    os.makedirs(out, exist_ok=True)
    for name in os.listdir(out):
        if name.endswith(".txt"):
            os.remove(os.path.join(out, name))
    # Bausteine des Testmodus liegen in <aus>/bausteine – jeder Lauf beginnt ohne
    shutil.rmtree(os.path.join(out, "bausteine"), ignore_errors=True)
    # ebenso ohne Arbeitsstand (sonst öffnet die App beim Start die letzte Blaupause), außer mit --sitzung
    if not a.sitzung:
        shutil.rmtree(os.path.join(out, "sitzung"), ignore_errors=True)
    open(os.path.join(out, "cmd.txt"), "w").close()

    if port_busy():
        raise SystemExit("Port 5173 ist belegt – läuft schon eine Instanz (z. B. npx tauri dev)? Abbruch, nichts gestört.")
    if a.bauen or not os.path.exists(APP):
        subprocess.run(["cargo", "build", "-q", "-p", "se-designer"], cwd=ROOT, check=True)

    vite = subprocess.Popen(["npx", "vite", "--logLevel", "warn"], cwd=ROOT, stdout=subprocess.DEVNULL,
                            stderr=subprocess.DEVNULL, start_new_session=True)
    app = None
    errors = 0
    try:
        wait(port_busy, 30, "Vite")
        env = dict(os.environ, SE_TEST_DIR=out)
        app = subprocess.Popen([APP], cwd=ROOT, env=env, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        wait(lambda: window_of(app.pid), 30, "App-Fenster")
        log_path = os.path.join(out, "log.txt")

        def log_lines():
            try:
                with open(log_path, encoding="utf-8") as f:
                    return f.read().splitlines()
            except FileNotFoundError:
                return []

        # bereit, sobald der Testmodus den ersten Befehl beantwortet
        with open(os.path.join(out, "cmd.txt"), "w") as f:
            f.write("bis Blaupausen\n")
        wait(lambda: len(log_lines()) >= 1, 40, "Testmodus der App")
        done = 1

        for line in lines:
            word, _, arg = line.partition(" ")
            if word == "fenster":
                # Fenstergröße setzen (Inhalt), z. B. „fenster 1400 900“ für gleich große Bilder
                w, _, hgt = arg.partition(" ")
                wid = window_of(app.pid)
                subprocess.run(["wmctrl", "-i", "-r", wid, "-b", "remove,maximized_vert,maximized_horz"], check=False)
                subprocess.run(["wmctrl", "-i", "-r", wid, "-e", f"0,-1,-1,{w},{hgt}"], check=True)
                time.sleep(1.0)
                print(f"fenster {w}x{hgt}")
                continue
            if word == "foto":
                name, _, pct = arg.partition(" ")
                path = os.path.join(out, f"{name or 'foto'}.png")
                wid = window_of(app.pid)
                subprocess.run(["import", "-window", wid, "-resize", f"{pct or 50}%", path], check=True)
                print(f"foto  {path}")
                continue
            with open(os.path.join(out, "cmd.txt"), "a", encoding="utf-8") as f:
                f.write(line + "\n")
            wait(lambda: len(log_lines()) > done, STEP_TIMEOUT, line)
            done += 1
            result = log_lines()[done - 1]
            ok = result.startswith("ok")
            errors += 0 if ok else 1
            print(("ok    " if ok else "FEHLER ") + (line if ok else result))
            if ok and word == "dump":
                with open(os.path.join(out, arg or "ui.txt"), encoding="utf-8") as f:
                    print("  | " + f.read().rstrip().replace("\n", "\n  | "))
    finally:
        if not a.behalten:
            if app:
                app.terminate()
            os.killpg(vite.pid, signal.SIGTERM)
        else:
            print(f"läuft weiter: App-PID {app.pid if app else '-'}, Vite-PID {vite.pid}")
    print(f"Ergebnisse: {out}")
    sys.exit(1 if errors else 0)


# ohne Grafikkarte (unsichtbarer Bildschirm) baut die App große Blaupausen deutlich langsamer auf
STEP_TIMEOUT = 180 if os.environ.get("SE_UNSICHTBAR") else 60

if __name__ == "__main__":
    if "--unsichtbar" in sys.argv[1:] and not os.environ.get("SE_UNSICHTBAR"):
        # sich selbst auf dem unsichtbaren Bildschirm neu starten
        here = os.path.dirname(os.path.abspath(__file__))
        os.execv(os.path.join(here, "unsichtbar.sh"), [os.path.join(here, "unsichtbar.sh"), sys.executable, os.path.abspath(__file__), *sys.argv[1:]])
    if not shutil.which("wmctrl") or not shutil.which("import"):
        raise SystemExit("braucht wmctrl und import (ImageMagick)")
    main()
