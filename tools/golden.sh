#!/usr/bin/env bash
# Harness de golden dev-only do módulo parity. Nunca é gate de produção.
# Uso: tools/golden.sh [--bless]
set -euo pipefail
cd "$(dirname "$0")/.."

if [ "${1:-}" = "--bless" ]; then
    AUY_BLESS=1 cargo test -p commons-auy --locked --test parity_golden golden_matches_fixture -- --exact
else
    cargo test -p commons-auy --locked --test parity_golden
fi
