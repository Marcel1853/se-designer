#!/usr/bin/env bash
# Lädt Spiel (+ Mods) und gibt eine Übersicht aus: Anzahl, Fehler, Überschreibungen, Planeten.
# Aufruf: tools/katalog.sh [--alle-mods] [--mod ID …] [--suche TEXT]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" && cargo run -q -p se-core --release --example katalog -- "$@"
