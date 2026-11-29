#!/usr/bin/env bash
# Prüft eine Blaupause: Round-Trip byte-gleich?, Grids, Blöcke, Masse, Überlappungen, unbekannte Blöcke,
# schwerste Blocktypen. Schreibt nichts.
# Aufruf: tools/blaupause.sh <bp.sbc> [--alle-mods]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" && cargo run -q -p se-core --release --example blaupause -- "$@"
