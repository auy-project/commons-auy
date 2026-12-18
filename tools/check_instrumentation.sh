#!/usr/bin/env bash
# Gate de cobertura por crate: todo crate AUY (exceto a própria telemetria) instrumenta ao menos
# uma operação com a API canônica. stdout é dado; stderr é log.
set -uo pipefail
cd "$(dirname "$0")/.."

missing=()
count=0
for crate in crates/*; do
    name=$(basename "$crate")
    if [ "$name" = "telemetry" ]; then
        continue
    fi
    count=$((count + 1))
    if ! rg -q 'auy_trace(_result)?!' "$crate/src"; then
        missing+=("$name")
    fi
done

if [ "${#missing[@]}" -gt 0 ]; then
    printf 'crates sem instrumentação: %s\n' "${missing[*]}" >&2
    exit 1
fi

printf 'instrumentação presente em %d crates\n' "$count"
