#!/usr/bin/env bash
# Gate de cobertura por namespace: todo módulo do crate (exceto a própria telemetria)
# instrumenta ao menos uma operação com a API canônica. stdout é dado; stderr é log.
set -uo pipefail
cd "$(dirname "$0")/.."

missing=()
count=0
for module in src/*; do
    [ -d "$module" ] || continue
    name=$(basename "$module")
    if [ "$name" = "telemetry" ]; then
        continue
    fi
    count=$((count + 1))
    if ! rg -q 'auy_trace(_result)?!' "$module"; then
        missing+=("$name")
    fi
done

if [ "${#missing[@]}" -gt 0 ]; then
    printf 'módulos sem instrumentação: %s\n' "${missing[*]}" >&2
    exit 1
fi

printf 'instrumentação presente em %d módulos\n' "$count"
