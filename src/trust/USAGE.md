# commons_auy::trust — guia de uso

Registro mínimo de uma política de confiança: quem responde (`Owner`), qual versão da allowlist
vale e o que força reavaliação. Use para dar forma a uma declaração antes de registrar um renderer,
uma origem ou uma lista permitida.

## Quando usar

- Em registries de terceiros (renderer HTML, auditoria CSS, origem de conteúdo).
- Quando uma allowlist precisa de dono e gatilho de reavaliação explícitos.
- Para impedir que política incompleta seja tratada como permissão.

Não use para decidir o que está na allowlist, comparar conteúdo ou autorizar uma requisição.

## Instalação

```toml
[dependencies]
commons-auy = "0.1.1"
```

## Caminho correto

```rust
use commons_auy::trust::{Owner, PolicyRecord};

let owner = Owner::try_new("auy-log")?;
let policy = PolicyRecord::try_new("auy-log", "v1", "allowlist.update")?;
assert_eq!(policy.owner().as_str(), owner.as_str());
assert_eq!(policy.allowlist_version(), "v1");
```

Todos os campos são texto curto de uma linha, não vazio. Um dono vazio, um gatilho multilinha ou um
campo acima de 128 bytes impedem a construção. Registro preenchido é dado validado, não selo de
segurança.

## Integração

- `commons_auy::audit` usa a política para nomear a regra que a reavalia.
- `commons_auy::operation` nomeia a operação que aplica a política.
- `commons_auy::telemetry` instrumenta `try_new` e o validador interno em `auy-trust`.

## Invariantes verificadas

`trust.owner_required` · `trust.trigger_required` · `trust.error_envelope`.

## Não fazer

- Não aceitar política ausente como permissão.
- Não repetir valor sensível em dono ou gatilho.
- Não tratar `PolicyRecord` como autorização.

## Verificação

```sh
cargo test -p commons-auy
cargo clippy -p commons-auy --all-targets -- -D warnings
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
