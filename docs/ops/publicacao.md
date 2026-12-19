# Publicação 0.1.0

**Status: contrato.** `commons-auy` `0.1.0`, fechado na revisão final de 2026-12-18. É a primeira
publicação: não há versão anterior nem baseline semver. Nenhuma versão publicada pode ser
reescrita; correção sai como `0.1.1`.

## Escopo

Um único crate publicado, `commons-auy`. Os contratos são namespaces dele
(`commons_auy::<nome>`) e cada `src/<nome>/` é um módulo com documentação colocalizada. Nenhum
crate interno é publicado, não há ordem folha → raiz e não há espera por índice entre publicações.
O nome já foi consultado no índice via `cargo search`; a reserva definitiva acontece no upload.

## Pré-requisitos

- `./tools/verify.sh` verde e changelog `0.1.0` fechado.
- `cargo package --list -p commons-auy` revisado: sem `target/`, golden, fixture, `.env` ou segredo.
- `cargo package -p commons-auy --locked` concluído; o `.crate` é retido como artefato de prova.
- `cargo publish -p commons-auy --dry-run --locked` concluído.
- Árvore limpa, com commit e tag `v0.1.0` antes do upload.
- Owners são de time, não conta pessoal; o token está em `~/.cargo/credentials.toml` ou provider
  do sistema, nunca em `Cargo.toml`, `.cargo/config.toml`, log ou histórico de shell.

## Comando de publicação

```sh
./tools/verify.sh
cargo package --list -p commons-auy
cargo package -p commons-auy --locked
cargo publish -p commons-auy --dry-run --locked
git tag -a v0.1.0 -m v0.1.0 && git push origin v0.1.0
cargo publish -p commons-auy --locked
```

`--locked` é obrigatório: o release não resolve dependência nova. `--allow-dirty` só é usado em
ensaio local com árvore suja; em release oficial, comite e tagueie antes. Não existe comando de
publicação para nenhum outro crate.

## Não fazer

- Publicar `src/<nome>/` como crate ou apresentar módulo interno como crate do consumidor.
- Publicar sem `cargo package --list`, `cargo package`, `--dry-run` e changelog fechado.
- Reutilizar `0.1.0` para corrigir conteúdo; use `0.1.1`.
- Usar yank como deleção; yank só esconde versão quebrada de novas resoluções.
