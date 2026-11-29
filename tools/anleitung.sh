#!/usr/bin/env bash
# Bauanleitung einer Blaupause ohne UI: Ebenen je Grid, Inseln, Stückliste mit Barren und Erz. Schreibt nichts.
# Aufruf: tools/anleitung.sh <bp.sbc> [--achse X|Y|Z] [--effizienz 3] [--alle-mods]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" && cargo run -q -p se-core --release --example anleitung -- "$@"
