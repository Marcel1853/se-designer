#!/usr/bin/env bash
# Arbeitsstand über einen Neustart (Einstellung „Beim Start“ = mit Verlauf): Lauf 1 löscht einen Block (ungespeichert),
# die App wird hart beendet; Lauf 2 startet neu, die App stellt den Stand selbst her, Strg+Z holt den Block zurück.
# Braucht die Panzer-Testblaupause (wird erzeugt) und X11; Abbruch, wenn Port 5173 belegt ist.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
OUT="${1:-$(mktemp -d)}"
mkdir -p "$OUT"
tools/testblaupause.sh private/test-blöcke/panzer/bp.sbc --filter LargeBlockArmor --max 20 > /dev/null
count() { grep -o '[0-9.]* Blöcke ·' "$1" | head -1 | tr -dc 0-9; }
tools/ui-test.py tools/sitzung/1-bearbeiten.txt --aus "$OUT" > "$OUT/lauf1.log.txt" || true
before="$(count "$OUT/vorher.txt")"
tools/ui-test.py tools/sitzung/2-neustart.txt --aus "$OUT" --sitzung > "$OUT/lauf2.log.txt" || true
after="$(count "$OUT/danach.txt")"; undo="$(count "$OUT/rückgängig.txt")"
echo "nach dem Löschen $before, nach dem Neustart $after, nach Strg+Z $undo Blöcke"
[ "$before" = "$after" ] && [ "$undo" = "$((after + 1))" ] || { echo "FEHLER: Arbeitsstand nicht wiederhergestellt"; exit 1; }
# Datei außerhalb ändern (Zeitstempel genügt) → Arbeitsstand verwerfen, Datei gilt
tools/ui-test.py tools/sitzung/1-bearbeiten.txt --aus "$OUT" > "$OUT/lauf3a.log.txt" || true
touch private/test-blöcke/panzer/bp.sbc
tools/ui-test.py tools/sitzung/3-geändert.txt --aus "$OUT" --sitzung > "$OUT/lauf3b.log.txt" || true
changed="$(count "$OUT/geändert.txt")"
echo "Datei außerhalb geändert: $changed Blöcke (Arbeitsstand verworfen)"
[ "$changed" = "$((after + 1))" ] || { echo "FEHLER: geänderte Datei nicht neu geöffnet"; exit 1; }
