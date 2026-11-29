#!/usr/bin/env bash
# Terminal-Einstellungen aus den Spiel-DLLs ableiten (Phase 17).
# Aufruf: tools/terminal-tabelle.sh <Ausgabeordner> [--uebernehmen]
#   Erzeugt im Ausgabeordner die IL-Texte (monodis) und terminal.json; mit --uebernehmen wird die Tabelle nach
#   crates/core/data/terminal.json kopiert. IL-Ausgaben bleiben im Ausgabeordner (Scratchpad), nie im Projekt.
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
OUT="${1:?Ausgabeordner angeben (Scratchpad)}"
BIN="${SE_GAME_DIR:-$HOME/.local/share/Steam/steamapps/common/SpaceEngineers}/Bin64"
mkdir -p "$OUT/il"
for d in Sandbox.Game:Sandbox.Game SpaceEngineers.Game:SE.Game SpaceEngineers.ObjectBuilders:OB VRage.Game:VRage.Game; do
  dll="${d%%:*}"; name="${d##*:}"
  [ -s "$OUT/il/$name.il" ] || monodis "$BIN/$dll.dll" > "$OUT/il/$name.il" 2>/dev/null
done
python3 -I "$ROOT/tools/terminal-tabelle.py" "$OUT/il" "$OUT/terminal.json" "$ROOT/tools/terminal-zusatz.json"
if [ "${2:-}" = "--uebernehmen" ]; then
  cp "$OUT/terminal.json" "$ROOT/crates/core/data/terminal.json"
  echo "übernommen → crates/core/data/terminal.json"
fi
