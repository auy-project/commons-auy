#!/usr/bin/env sh
# Gate `fmt.check` estendido.
#
# `cargo fmt` formata apenas o que pertence a um alvo Cargo. Arquivo de `src/` fora do
# grafo de módulos (por exemplo, `...test.rs` sem a declaração
# `#[cfg(test)] #[path = "...test.rs"] mod tests;`) não é visto e escapa do gate.
# Este script roda rustfmt em todo `src/` depois do cargo fmt.
set -eu
cd "$(dirname "$0")/.."

"${CARGO:-cargo}" fmt --all --check
find . -path ./target -prune -o -path '*/src/*.rs' -print0 |
    xargs -0 rustfmt --check --edition 2024
