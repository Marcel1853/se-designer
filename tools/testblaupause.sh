#!/usr/bin/env bash
# Test-Blaupause mit vielen Blöcken nebeneinander erzeugen (Modelle einzeln ansehen).
# Aufruf: tools/testblaupause.sh [ziel/bp.sbc] [--klein] [--filter Text] [--max N] [--ebenen]
# Standardziel: private/test-blöcke/bp.sbc (nicht eingecheckt)
set -euo pipefail
ROOT="$(cd "$(dirname "$0")/.." && pwd)"
cd "$ROOT"
case "${1:-}" in *.sbc) target="$1"; shift ;; *) target="private/test-blöcke/bp.sbc" ;; esac
cargo run -q -p se-core --release --example testblaupause -- "$target" "$@"
