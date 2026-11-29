#!/usr/bin/env bash
# Physik einer Blaupause: Triebwerke mit Kraftrichtung, Schub/TWR je Richtung, Schweben, Strom, Wasserstoff,
# Annahmen. Schreibt nichts.
# Aufruf: tools/physik.sh <bp.sbc> [Planet] [Durchmesser_m] [Höhe_m] [--alle-mods]
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT" && cargo run -q -p se-core --release --example physik -- "$@"
