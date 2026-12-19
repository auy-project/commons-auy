# Publicação 0.1.1

**Status: contrato.** `commons-auy` `0.1.1`, fechado em 2026-12-19. `0.1.0` já está no crates.io e
é imutável: esta versão refina a documentação exposta no docs.rs, inclusive a nível de função, sem
mudar a API. A próxima correção sai como `0.1.2`.

## Escopo

Um único crate publicado, `commons-auy`. Os contratos são namespaces dele
(`commons_auy::<nome>`) e cada `src/<nome>/` é um módulo com documentação colocalizada. Nenhum
crate interno é publicado, não há ordem folha → raiz e não há espera por índice entre publicações.

## Pré-requisitos

- `./tools/verify.sh` verde e changelog `0.1.1` fechado.
- `cargo package --list -p commons-auy` revisado: sem `target/`, golden, fixture, `.env` ou segredo.
- `cargo package -p commons-auy --locked` concluído; o `.crate` é retido como artefato de prova.
- `cargo publish -p commons-auy --dry-run --locked` concluído.
- Árvore limpa, com commit e tag `v0.1.1` antes do upload.
- `CARGO_REGISTRY_TOKEN` configurado como secret do repositório; nunca em `Cargo.toml`,
  `.cargo/config.toml`, log ou histórico de shell.

## Comando de publicação

```sh
./tools/verify.sh
cargo package --list -p commons-auy
cargo package -p commons-auy --locked
cargo publish -p commons-auy --dry-run --locked
git tag -a v0.1.1 -m v0.1.1 && git push origin v0.1.1
```

O job `publish (tag v*)` do CI executa `cargo publish -p commons-auy --locked`. Não publique
localmente a mesma tag: isso tentaria um upload duplicado. `--locked` é obrigatório: o release não
resolve dependência nova. `--allow-dirty` só é usado em ensaio local com árvore suja.

## Não fazer

- Publicar `src/<nome>/` como crate ou apresentar módulo interno como crate do consumidor.
- Publicar sem `cargo package --list`, `cargo package`, `--dry-run` e changelog fechado.
- Reutilizar `0.1.0` ou `0.1.1` para corrigir conteúdo; use `0.1.2`.
- Usar yank como deleção; yank só esconde versão quebrada de novas resoluções.
