#!/usr/bin/env bash
# Protokolle (Phase 38) ohne Fenster: `se-designer --mcp` im Testmodus schreibt Startzeile ins Programm-Log und jeden
# Werkzeug-Aufruf (ok und Fehler) ins MCP-Log; ein Testabsturz (SE_TEST_PANIC) hinterlässt absturz-*.log. Danach prüft
# der Ablauf tools/protokolle/fenster.txt das Fenster „Logs“ (Programm, MCP, Abstürze, Fehlerbericht).
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
OUT="${1:-$(mktemp -d)}"
rm -rf "$OUT/logs"; mkdir -p "$OUT"
cargo build -q -p se-designer
BIN="target/debug/se-designer"
printf '%s\n' \
  '{"jsonrpc":"2.0","id":1,"method":"initialize","params":{"protocolVersion":"2025-06-18","capabilities":{},"clientInfo":{"name":"protokoll-test","version":"1"}}}' \
  '{"jsonrpc":"2.0","id":2,"method":"tools/call","params":{"name":"search_blocks","arguments":{"query":"armor"}}}' \
  '{"jsonrpc":"2.0","id":3,"method":"tools/call","params":{"name":"gibt_es_nicht","arguments":{"x":1}}}' \
  | SE_TEST_DIR="$OUT" "$BIN" --mcp > "$OUT/mcp-antworten.json" 2> /dev/null
SE_TEST_DIR="$OUT" SE_TEST_PANIC=1 "$BIN" --mcp < /dev/null > /dev/null 2>&1 || true
start=$(grep -c "gestartet (MCP (stdio))" "$OUT/logs/se-designer.log" || true)
client=$(grep -c "Verbindung: protokoll-test 1" "$OUT/logs/mcp.log" || true)
ok=$(grep -c "search_blocks .* → ok" "$OUT/logs/mcp.log" || true)
bad=$(grep -c "WARN  \[mcp\] gibt_es_nicht .* → Fehler" "$OUT/logs/mcp.log" || true)
crash=$(grep -l "Fehler: Testabsturz" "$OUT"/logs/absturz-*.log 2>/dev/null | wc -l)
echo "Startzeile $start, Verbindung $client, Aufruf ok $ok, Aufruf Fehler $bad, Absturzbericht $crash"
[ "$start" -ge 1 ] && [ "$client" = 1 ] && [ "$ok" = 1 ] && [ "$bad" = 1 ] && [ "$crash" = 1 ] || { echo "FEHLER: Protokolle"; exit 1; }
if [ "${2:-}" = "--ui" ]; then
  tools/ui-test.py tools/protokolle/fenster.txt --aus "$OUT" > "$OUT/fenster-lauf.log" 2>&1 || { echo "FEHLER: Fenster Logs"; tail -5 "$OUT/fenster-lauf.log"; exit 1; }
  if grep -q "^fehler" "$OUT/log.txt"; then echo "FEHLER: Fenster Logs"; grep "^fehler" "$OUT/log.txt"; exit 1; fi
  if grep -q "ERROR \[ui\]" "$OUT/logs/se-designer.log"; then echo "FEHLER: Fehler der Oberfläche im Log"; grep "ERROR \[ui\]" "$OUT/logs/se-designer.log"; exit 1; fi
  ls "$OUT"/logs/fehlerbericht-*.txt > /dev/null 2>&1 || { echo "FEHLER: kein Fehlerbericht"; exit 1; }
  if grep -q "$HOME" "$OUT"/logs/fehlerbericht-*.txt; then echo "FEHLER: Benutzerordner im Fehlerbericht"; exit 1; fi
  echo "Fenster Logs ok, Fehlerbericht ohne Benutzerordner"
fi
