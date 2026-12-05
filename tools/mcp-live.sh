#!/usr/bin/env bash
# MCP-Server live in der App: startet die App im Testmodus mit eingeschaltetem MCP-Server (Port 47999, damit eine
# laufende App auf dem Standard-Port nicht stört), schickt per HTTP initialize, tools/list und remove_blocks und
# prüft über den Ablauf tools/mcp/live.txt, dass die Oberfläche die Änderung zeigt und Strg+Z sie zurücknimmt.
# Speichert nichts. Braucht X11 und die Panzer-Testblaupause (wird erzeugt).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
OUT="${1:-$(mktemp -d)}"
PORT=47999
mkdir -p "$OUT"
rm -f "$OUT"/vorher.txt "$OUT"/nachher.txt "$OUT"/rückgängig.txt
tools/testblaupause.sh private/test-blöcke/panzer/bp.sbc --filter LargeBlockArmor --max 20 > /dev/null
# Einstellungen des Testlaufs: Vorlage wie in der App (eigene Datei), dazu MCP an
python3 - "$OUT/settings.json" "$PORT" <<'PY'
import json, os, sys
dst, port = sys.argv[1], int(sys.argv[2])
src = os.path.expanduser("~/.config/de.marcel.sedesigner/settings.json")
s = json.load(open(dst if os.path.exists(dst) else src)) if (os.path.exists(dst) or os.path.exists(src)) else {}
s.update({"mcpEnabled": True, "mcpPort": port})
json.dump(s, open(dst, "w"))
PY
tools/ui-test.py tools/mcp/live.txt --aus "$OUT" > "$OUT/lauf.log.txt" 2>&1 &
UI=$!
for _ in $(seq 120); do [ -f "$OUT/vorher.txt" ] && break; sleep 0.5; done
rpc() { curl -s -X POST -H 'Content-Type: application/json' "http://127.0.0.1:$PORT/mcp" -d "$1"; }
rpc '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"test","version":"1"}}}' > "$OUT/mcp-init.json"
code=$(curl -s -o /dev/null -w '%{http_code}' -X POST -H 'Content-Type: application/json' "http://127.0.0.1:$PORT/mcp" -d '{"jsonrpc":"2.0","method":"notifications/initialized"}')
tools=$(rpc '{"jsonrpc":"2.0","id":2,"method":"tools/list"}' | python3 -c 'import sys,json; print(len(json.load(sys.stdin)["result"]["tools"]))')
forbidden=$(curl -s -o /dev/null -w '%{http_code}' -X POST -H 'Origin: http://example.com' "http://127.0.0.1:$PORT/mcp" -d '{}')
rpc '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"remove_blocks","arguments":{"indices":[0]}}}' > "$OUT/mcp-remove.json"
wait $UI || true
count() { grep -o '[0-9.]* Blöcke ·' "$1" | head -1 | tr -dc 0-9; }
before="$(count "$OUT/vorher.txt")"; after="$(count "$OUT/nachher.txt" 2>/dev/null || echo)"; undo="$(count "$OUT/rückgängig.txt" 2>/dev/null || echo)"
echo "Benachrichtigung $code, $tools Werkzeuge, fremde Webseite $forbidden; Blöcke vorher $before, nach der KI $after, nach Strg+Z $undo"
[ "$code" = 202 ] && [ "$tools" -ge 15 ] && [ "$forbidden" = 403 ] && [ "$after" = "$((before - 1))" ] && [ "$undo" = "$before" ] \
  || { echo "FEHLER: MCP live"; cat "$OUT/mcp-remove.json"; exit 1; }
