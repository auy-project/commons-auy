#!/usr/bin/env bash
# Gate único do crate commons-auy. stdout é dado; stderr é log.
# intenção declarada: --allow-dirty prova o artefato; CI roda em árvore limpa
# Uso: ./tools/verify.sh [--json] [--strict]
set -uo pipefail
cd "$(dirname "$0")/.."

json=0
strict=0
for arg in "$@"; do
    case "$arg" in
        --json) json=1 ;;
        --strict) strict=1 ;;
        *) printf 'flag desconhecida: %s\n' "$arg" >&2; exit 2 ;;
    esac
done

passed=()
failed=()
not_measured=(
    'proof.verus (opcional;habilite no crate com opt-in)'
    'proof.no_cheating (opcional;depende de Verus)'
    'proof.fmt (opcional;verusfmt)'
    'obs.instrument.coverage.per_function (acessores e const fn ficam fora da regra de decisão)'
    'feature.matrix (cargo-hack ausente)'
    'api.snapshot (cargo-public-api ausente)'
    'api.semver (cargo-semver-checks ausente;sem baseline)'
    'mutants.contract (cargo-mutants ausente)'
    'fuzz.continuous (fora do verify)'
    'quality.sonar.token (SONAR_TOKEN ausente)'
    'quality.sonar (job de CI;exige servidor)'
)
not_applicable=(
    'miri.smoke (sem unsafe)'
    'test.e2e (bibliotecas puras,sem adaptador)'
)

run() {
    local gate=$1
    shift
    printf '[%s] %s\n' "$gate" "$*" >&2
    # Em --json, todo output dos gates vai para stderr: stdout é só o envelope.
    if [ "$json" -eq 1 ]; then
        if "$@" 1>&2; then
            passed+=("$gate")
        else
            failed+=("$gate")
        fi
    elif "$@"; then
        passed+=("$gate")
    else
        failed+=("$gate")
    fi
}

run fmt.check tools/check_fmt.sh
run lint.clippy cargo clippy --workspace --all-targets --all-features --locked -- -D warnings
run lint.clippy.min cargo clippy --workspace --all-targets --no-default-features --locked -- -D warnings
run test.unit cargo test --workspace --all-features --locked
run test.no_default cargo test --workspace --no-default-features --locked
run obs.instrument cargo test -p commons-auy --lib --locked
run obs.instrument.coverage tools/check_instrumentation.sh
run obs.otlp cargo test -p commons-auy --all-features --locked --test telemetry_otel_boundary
run parity.golden tools/golden.sh
run deps.policy cargo deny check
run deps.unused cargo machete
run doc.build env RUSTDOCFLAGS=-D\ warnings cargo doc --workspace --no-deps --all-features --locked
run doc.typos typos
run manifest.identity tools/check_manifest.sh
run size.file_length tools/check_file_length.sh src
run pkg.check cargo package -p commons-auy --allow-dirty --locked
run pkg.dry_run cargo publish --dry-run -p commons-auy --allow-dirty --locked

success=true
if [ "${#failed[@]}" -gt 0 ]; then
    success=false
fi
if [ "$strict" -eq 1 ] && [ "${#not_measured[@]}" -gt 0 ]; then
    success=false
fi

arr_json() {
    if [ "$#" -eq 0 ]; then
        printf '[]'
    else
        printf '%s\n' "$@" | jq -R . | jq -s .
    fi
}

if [ "$json" -eq 1 ]; then
    jq -n \
        --argjson success "$success" \
        --arg command './tools/verify.sh' \
        --argjson passed "$(arr_json "${passed[@]}")" \
        --argjson failed "$(arr_json "${failed[@]}")" \
        --argjson not_measured "$(arr_json "${not_measured[@]}")" \
        --argjson not_applicable "$(arr_json "${not_applicable[@]}")" \
        '{success: $success, command: $command, data: {passed: $passed, failed: $failed, not_measured: $not_measured, not_applicable: $not_applicable}}'
else
    printf 'verify: %s (%d gates, %d falhas)\n' "$success" "${#passed[@]}" "${#failed[@]}"
    printf 'not_measured: %s\n' "${not_measured[@]}" >&2
    printf 'not_applicable: %s\n' "${not_applicable[@]}" >&2
fi

[ "$success" = true ]
