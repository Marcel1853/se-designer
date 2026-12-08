#!/usr/bin/env bash
# Alle Prüfungen auf einmal. Eine Zeile je Prüfung, Exit 1 bei Fehlern.
# Aufruf: tools/test-all.sh [--app] [--ui] [--unsichtbar]
#   --app: zusätzlich die Tauri-App bauen (dauert länger)
#   --ui:  zusätzlich alle Oberflächen-Abläufe aus tools/ui-abläufe/ (tools/ui-test.py, braucht X11; übersprungen, wenn Port 5173 belegt)
#   --unsichtbar: alles auf einem unsichtbaren Bildschirm (tools/unsichtbar.sh), keine Fenster auf dem echten
set -uo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
case " $* " in *" --unsichtbar "*)
  # einmal für den ganzen Lauf auf dem unsichtbaren Bildschirm neu starten
  [ -z "${SE_UNSICHTBAR:-}" ] && exec "$ROOT/tools/unsichtbar.sh" "$0" "$@"
esac
cd "$ROOT"
OUT="$(mktemp -d)"
trap 'rm -rf "$OUT"' EXIT
failed=0

# Ausgabe je Prüfung in $OUT/<kurzname>.log
run() {
  local key="$1" name="$2"; shift 2
  if "$@" > "$OUT/$key.log" 2>&1; then
    echo "OK     $name"
  else
    echo "FEHLER $name"
    tail -25 "$OUT/$key.log" | sed 's/^/       /'
    failed=1
  fi
}

run tests "Rust-Tests (se-core, mit echten Spieldaten)" cargo test -q -p se-core
grep -h "test result" "$OUT/tests.log" | awk '{p+=$4; f+=$6} END {print "       " p " bestanden, " f " fehlgeschlagen"}'
run mcp "MCP-Server (KI baut ein Schiff über JSON-RPC)" cargo test -q -p se-mcp
run clippy "Clippy (Warnungen = Fehler)" cargo clippy -q --workspace --all-targets -- -D warnings
run i18n "Sprachdateien de/en" tools/i18n-check.sh
run tsc "TypeScript-Typprüfung" npm run -s typecheck
run katalog "Katalog mit allen installierten Mods" tools/katalog.sh --alle-mods
if grep -qE "Fehler: [1-9]" "$OUT/katalog.log"; then echo "FEHLER Lesefehler im Katalog"; failed=1; fi
grep -h "Blöcke " "$OUT/katalog.log" | head -1 | sed 's/^/       /'
case " $* " in *" --app "*)
  run build "Frontend bauen" npm run -s build
  run app "Tauri-App bauen" cargo build -q -p se-designer
esac
case " $* " in *" --ui "*)
  if (exec 3<>/dev/tcp/127.0.0.1/5173) 2>/dev/null; then
    echo "--     Oberflächen-Rauchtest übersprungen (Port 5173 belegt – läuft eine andere Instanz?)"
  else
    cargo build -q -p se-designer
    tools/testblaupause.sh --max 60 > /dev/null   # für den Ablauf „modelle“
    tools/testblaupause.sh private/test-blöcke/panzer/bp.sbc --filter LargeBlockArmor --max 20 > /dev/null   # „malen“
    tools/testblaupause.sh private/test-blöcke/triebwerke/bp.sbc --filter Thrust --max 8 > /dev/null   # „komfort“
    tools/testblaupause.sh private/test-blöcke/räder/bp.sbc --filter Suspension > /dev/null   # „räder“
    tools/testblaupause.sh private/test-blöcke/spiegeln/bp.sbc --filter LargeBlockArmorBlock --max 1 --ebenen > /dev/null   # „spiegeln“
    tools/testblaupause.sh private/test-blöcke/förder/bp.sbc --filter LargeBlockConveyor --max 2 > /dev/null   # „förderweg“
    tools/testblaupause.sh private/test-blöcke/inventar/bp.sbc --filter LargeBlockSmallContainer --max 1 > /dev/null   # „inventar“
    tools/testblaupause.sh private/test-blöcke/sensor/bp.sbc --filter SensorBlock/LargeBlockSensor --max 1 > /dev/null   # „terminal“
    tools/testblaupause.sh private/test-blöcke/zone/bp.sbc --filter SafeZoneBlock/SafeZoneBlock --max 1 > /dev/null   # „sicherheitszone“
    tools/testblaupause.sh private/test-blöcke/rotor/bp.sbc --filter MotorStator/LargeStator --max 1 > /dev/null   # „terminal-winkel“
    tools/testblaupause.sh private/test-blöcke/reichweite/bp.sbc --filter RadioAntenna/LargeBlockRadioAntenna --max 1 > /dev/null   # „reichweite“
    for f in tools/ui-abläufe/*.txt; do
      n="$(basename "$f" .txt)"
      # „räder“ braucht die Testkopie eines Rovers ohne Räder (private/blueprints/Rover-Test)
      if [ "$n" = "räder" ] && [ ! -f private/blueprints/Rover-Test/bp.sbc ]; then
        echo "--     Oberfläche: räder übersprungen (private/blueprints/Rover-Test/bp.sbc fehlt)"; continue
      fi
      if { [ "$n" = "schnitt" ] || [ "$n" = "funktion" ] || [ "$n" = "förder" ] || [ "$n" = "lod" ]; } && [ ! -f "private/blueprints/Statische Blockkonstruktion 8549/bp.sbc" ]; then
        echo "--     Oberfläche: $n übersprungen (Testkopie fehlt)"; continue
      fi
      if { [ "$n" = "fahrtrichtung" ] || [ "$n" = "ausrichten" ] || [ "$n" = "hauptgrid" ]; } && [ ! -f "private/blueprints/Small Grid 2874/bp.sbc" ]; then
        echo "--     Oberfläche: $n übersprungen (Testkopie Small Grid 2874 fehlt)"; continue
      fi
      if [ "$n" = "gelenke" ] && [ ! -f "private/blueprints/workshop-2923012732 Theta Outpost/bp.sbc" ]; then
        echo "--     Oberfläche: gelenke übersprungen (Testkopie Theta Outpost fehlt)"; continue
      fi
      run "ui-$n" "Oberfläche: $n" tools/ui-test.py "$f" --aus "$OUT/ui-$n"
      grep -c "^ok" "$OUT/ui-$n.log" | sed 's/^/       /; s/$/ Schritte ok/'
      grep -m2 "^FEHLER" "$OUT/ui-$n.log" | sed 's/^/       /'
    done
    run sitzung "Oberfläche: Arbeitsstand über Neustart" tools/sitzung.sh "$OUT/sitzung"
    tail -2 "$OUT/sitzung.log" | sed 's/^/       /'
    run mcplive "Oberfläche: MCP-Server live (KI ändert, Ansicht folgt, Strg+Z)" tools/mcp-live.sh "$OUT/mcplive"
    tail -1 "$OUT/mcplive.log" | sed 's/^/       /'
    run protokolle "Oberfläche: Protokolle (Log-Dateien, MCP-Log, Absturzbericht, Fenster Logs, Fehlerbericht)" tools/protokolle.sh "$OUT/protokolle" --ui
    tail -1 "$OUT/protokolle.log" | sed 's/^/       /'
  fi
esac
exit $failed
