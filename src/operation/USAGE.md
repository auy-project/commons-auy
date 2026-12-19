# commons_auy::operation — guia de uso

Nome canônico `module.operation` para span, log estruturado, tool de agente e evento. Use quando um
identificador precisa ter uma única grafia em todas as superfícies.

## Quando usar

- Para nomear uma operação registrada, um span `tracing`, um toolname ou um evento.
- Para validar um nome vindo de fora (CLI, config, pedido de agente) antes de usá-lo.
- Para derivar módulo e operação a partir do mesmo texto validado.

Não use para registrar operações, autorizar, rotear ou garantir unicidade global: isso pertence ao
registry de cada crate.

## Instalação

```toml
[dependencies]
commons-auy = "0.1.1"
```

## Caminho correto

```rust
use commons_auy::operation::{ModuleName, OperationId};

let id = OperationId::try_new("router.asset.missing")?;
assert_eq!(id.module().as_str(), "router");
assert_eq!(id.operation(), "asset.missing");
assert_eq!(id.as_str(), "router.asset.missing");

let module = ModuleName::try_new("router")?;
assert_eq!(module.as_str(), "router");
```

Um id aceito tem ao menos dois segmentos e alfabeto fechado: começa com letra minúscula, segue com
`[a-z0-9_]`; a operação pode ser qualificada (`router.asset.missing`). O módulo é o primeiro
segmento; a operação é o restante.

## Integração

- `commons_auy::diagnostic` usa o id nos códigos estáveis do envelope de erro.
- `commons_auy::telemetry` usa `module.operation` como nome de span; `OperationId` é a forma canônica.
- `commons_auy::agent::ToolId` é derivado do id pelo adaptador, nunca por concatenação livre.

## Invariantes verificadas

`operation.id_qualified` · `operation.single_spelling` · `operation.module_closed` ·
`operation.error_envelope`.

## Não fazer

- Não aceitar `&str` cru em `span!`, `toolname` ou nome de evento.
- Não construir o id por concatenação sem validar o resultado.
- Não comparar ids por prefixo de string: compare o tipo.

## Verificação

```sh
cargo test -p commons-auy
cargo clippy -p commons-auy --all-targets -- -D warnings
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
