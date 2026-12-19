# commons_auy::spec — guia de uso

Contrato de tabela gerada: cabeçalho determinístico e hash SHA-256 do insumo normativo. Use quando
um arquivo Rust derivado de TOML precisa provar que está em dia sem conhecer o schema do dono.

## Quando usar

- Para declarar `source`, `generator` e o hash do TOML normativo.
- Para gerar um cabeçalho estável que proíbe edição manual (`@generated`).
- Para verificar, no gate, se a tabela e o insumo divergiram.

Não use para parsear TOML, gerar a tabela nem definir o schema: isso permanece no crate dono.

## Instalação

O namespace `spec` faz parte do crate `commons-auy`; o consumidor não usa dependência de caminho.

```toml
[dependencies]
commons-auy = "0.1.0"
```

## Caminho correto

```rust
use commons_auy::spec::{digest, GeneratedTable, GENERATED_MARKER};

let source = b"elements = []";
let table = GeneratedTable::new("spec/elements.toml", "tools/gen_spec.py", digest(source));
let header = table.header();
assert!(header.starts_with(&format!("// {GENERATED_MARKER}")));
assert!(table.verify(source, &format!("{header}conteudo")).is_ok());
```

O cabeçalho não contém timestamp, caminho absoluto nem host; o hash é SHA-256 em hexadecimal
minúsculo. Insumo alterado sem regerar a tabela é recusado com `Error::DigestMismatch`; tabela sem
o cabeçalho canônico, com `Error::HeaderMismatch`.

## Integração

- `commons_auy::parity` compara a saída derivada; `commons_auy::spec` prova frescor da tabela.
- `commons_auy::telemetry` instrumenta `header`, `sha256_hex`, `verify`, `digest` e `hex` em `auy-spec`.
- O gerador de cada crate dono continua dentro do próprio crate.

## Invariantes verificadas

`spec.digest_pinned` · `spec.header_stable` · `spec.stale_rejected`.

## Não fazer

- Não incluir data/hora ou caminho absoluto no cabeçalho.
- Não aceitar tabela sem marcador por conveniência.
- Não tratar hash em dia como prova de correção do conteúdo.

## Verificação

```sh
cargo test -p commons-auy
cargo clippy -p commons-auy --all-targets -- -D warnings
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
