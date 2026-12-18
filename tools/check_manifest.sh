#!/usr/bin/env bash
# Gate `manifest.identity` (docs/11 §5): identidade crates.io e artefato mínimo.
set -euo pipefail
cd "$(dirname "$0")/.."

remote=$(git remote get-url origin | sed -E 's#^git@([^:]+):#https://\1/#; s#\.git$##')
meta=$(cargo metadata --no-deps --format-version 1)
status=0

fail() {
    printf 'manifest.identity: %s\n' "$1" >&2
    status=1
}

while IFS=$'\t' read -r name version license repository description rust_version readme keywords categories publish manifest; do
    dir=$(dirname "$manifest")
    [ -n "$name" ] || fail "name vazio"
    [ -n "$version" ] || fail "$name: version vazio"
    [ -n "$license" ] || fail "$name: license vazio"
    [ -n "$repository" ] || fail "$name: repository vazio"
    [ -n "$description" ] || fail "$name: description vazio"
    [ -n "$rust_version" ] || fail "$name: rust-version vazio"
    [ -n "$readme" ] || fail "$name: readme vazio"
    { [ "$keywords" -ge 1 ] && [ "$keywords" -le 5 ]; } || fail "$name: keywords fora de 1..5"
    { [ "$categories" -ge 1 ] && [ "$categories" -le 5 ]; } || fail "$name: categories fora de 1..5"
    [ "$repository" = "$remote" ] || fail "$name: repository '$repository' != origin '$remote'"
    if [ "$publish" != "false" ]; then
        for artifact in README.md LICENSE-APACHE LICENSE-MIT CHANGELOG.md; do
            [ -f "$dir/$artifact" ] || fail "$name: falta $artifact"
        done
    fi
done < <(printf '%s\n' "$meta" | jq -r '
    .packages[] | [
        .name, .version, (.license // ""), (.repository // ""), (.description // ""),
        (.rust_version // ""), (.readme // ""), ((.keywords | length) | tostring),
        ((.categories | length) | tostring), (.publish | tostring), .manifest_path
    ] | @tsv')

if [ "$status" -eq 0 ]; then
    printf 'manifest.identity: ok\n'
fi
exit "$status"
