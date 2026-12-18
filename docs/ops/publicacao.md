# Publicação 0.1.0

**Status: contrato.** Versão `0.1.0` fechada na revisão final de 2026-12-18. Nenhuma versão publicada pode ser reescrita; correção sai como `0.1.1`.

## Escopo

Onze crates no workspace; dez publicáveis e `spec-auy` como ferramenta interna (`publish = false`). Os nomes foram consultados no índice via `cargo search` e não apresentaram conflito; a reserva definitiva acontece no upload.

## Ordem

A ordem é folha → raiz. `telemetry-auy` é a única folha publicável agora: seus testes e dependências não apontam para outro crate do workspace. Os demais dependem de `telemetry-auy`; `telemetry-otel-auy` também.

```text
telemetry-auy
  → agent-auy, audit-auy, cache-auy, diagnostic-auy, operation-auy, parity-auy, semantic-auy, trust-auy
  → telemetry-otel-auy
spec-auy: não publicar
```

Aguardar o índice entre uma publicação e outra. Um `--dry-run` dos consumidores falha enquanto `telemetry-auy` não existir no registry: isso é esperado, não defeito de manifesto.

## Comandos locais

```sh
make check                                      # gate único; não depende de CI
cargo package -p telemetry-auy --list --allow-dirty
cargo publish -p telemetry-auy --dry-run --locked --allow-dirty
cargo publish -p telemetry-auy --locked
# aguardar índice
cargo publish -p diagnostic-auy --dry-run --locked --allow-dirty
cargo publish -p diagnostic-auy --locked
# ... demais,
# por fim:
cargo publish -p telemetry-otel-auy --dry-run --locked --allow-dirty
cargo publish -p telemetry-otel-auy --locked
```

`--allow-dirty` só é usado enquanto a árvore não estiver limpa; em release oficial, comite e tagueie antes. `--locked` é obrigatório: o release não resolve dependência nova.

## Token e tag

Token fica em `~/.cargo/credentials.toml` ou provider do sistema; nunca em `Cargo.toml`, `.cargo/config.toml`, log ou histórico de shell. Owners são de time, não conta pessoal.

Após o último upload: `git tag -a v0.1.0 -m v0.1.0 && git push origin v0.1.0`. O `.crate` de cada publicação é retido como artefato de prova.

## Não fazer

- Publicar sem `cargo package --list`, `--dry-run` e changelog fechado.
- Publicar `spec-auy` ou um `.crate` com `target/`, golden, fixture, `.env` ou segredo.
- Reutilizar `0.1.0` para corrigir conteúdo; use `0.1.1`.
- Usar yank como deleção; yank só esconde versão quebrada de novas resoluções.
