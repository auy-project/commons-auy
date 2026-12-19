<div align="center">

# commons-auy

Contratos tipados e reutilizáveis entre as libs AUY — um crate publicado, onze namespaces.

[![License](https://img.shields.io/badge/license-MIT%20OR%20Apache--2.0-2b3a42?style=for-the-badge)](./LICENSE-MIT)
[![Rust](https://img.shields.io/badge/rust-1.92%2B-DEA584?style=for-the-badge&logo=rust&logoColor=000)](https://www.rust-lang.org/)
[![Version](https://img.shields.io/badge/version-0.1.0-009739?style=for-the-badge)](https://crates.io/crates/commons-auy)
[![Docs](https://img.shields.io/badge/docs.rs-commons--auy-6E56CF?style=for-the-badge)](https://docs.rs/commons-auy)

</div>

`commons-auy` é a superfície pública única dos contratos compartilhados por `html`, `template`,
`css`, `router` e demais libs AUY. Cada tipo é validado na construção, a ordem canônica é
garantida por construção e a fronteira de cada contrato é explícita: o que ele prova e o que não
prova está em [`MODULE.md`](./MODULE.md), não em convenção de nome. Não há daemon, servidor nem
custo oculto por padrão: `default = []`, com `diag-macro` e `otlp` sob demanda.

## Instalação

```toml
[dependencies]
commons-auy = "0.1.0"
```

Uma dependência, uma versão, um ponto de atualização. As features são `diag-macro` (para
`diag_compile_error!`) e `otlp` (para `telemetry_otel::init`); nenhuma é habilitada por padrão.

## Uso

```rust
use commons_auy::diagnostic::{
    Code, Diagnostic, DiagnosticInput, Message, Reproduce, Retryability, Severity,
};

fn missing_asset() -> Result<Diagnostic, commons_auy::diagnostic::Error> {
    Ok(Diagnostic::from_input(DiagnosticInput {
        code: Code::try_new("asset.missing")?,
        message: Message::try_new("Chave ausente no manifesto.")?,
        reproduce: Reproduce::try_new("cargo test -p commons-auy")?,
        hint: None,
        severity: Severity::Error,
        retryable: Retryability::No,
    }))
}
```

### Namespaces

| Namespace | Contrato |
|---|---|
| [`agent`](src/agent/MODULE.md) | Vocabulário fechado de fragmentos, eventos de stream e decisões de confirmação. |
| [`audit`](src/audit/MODULE.md) | Achados com regra nomeada, posição e ordem determinística. |
| [`cache`](src/cache/MODULE.md) | Classe de cacheabilidade e header derivado, total sobre o enum. |
| [`diagnostic`](src/diagnostic/MODULE.md) | Envelope de erro canônico, com ordem estável e reprodução. |
| [`operation`](src/operation/MODULE.md) | Identidade `module.operation` usada por span, log, tool e evento. |
| [`parity`](src/parity/MODULE.md) | Comparação de bytes; DOM e julgamento humano ficam marcados como evidência. |
| [`semantic`](src/semantic/MODULE.md) | Nó semântico com projeções derivadas por `match` exaustivo. |
| [`spec`](src/spec/MODULE.md) | Cabeçalho canônico e frescor por hash de tabela gerada. |
| [`telemetry`](src/telemetry/MODULE.md) | Política de campos, redação fail-closed e instrumentação por função. |
| [`telemetry_otel`](src/telemetry_otel/MODULE.md) | Adaptador OTLP opcional, inicializado explicitamente pelo composition root. |
| [`trust`](src/trust/MODULE.md) | Registro de política: dono, versão da allowlist e gatilho de reavaliação. |

## Por que os módulos ficam em `src/<nome>/`?

O `commons-auy` não "exporta outros crates": ele publica, como namespaces, os contratos que antes
eram crates separados. A mudança está registrada na
[ADR 0003 — Superfície única de publicação](docs/adr/0003-superficie-unica-publicacao.md).

Antes havia dez folhas publicáveis mais `spec-auy`, com upload folha → raiz e espera pelo índice
entre cada publicação. Isso obrigava o consumidor a conhecer a topologia interna, coordenava onze
manifests e fazia o `cargo package` da raiz depender de uma publicação prévia. Agora existe um
`Cargo.toml`, uma versão e um único comando de publicação: `cargo publish -p commons-auy --locked`.

- **Código:** `src/<nome>/`. Os namespaces preservam a fronteira de cada contrato sem criar uma
  identidade de registro por contrato. `Error`, `Field`, `Severity` e `TextReason` continuam
  distintos porque pertencem a namespaces diferentes; nada é achatado na raiz.
- **Testes:** colocalizados em `src/<nome>/*.test.rs` e de integração em `tests/`. O pacote é
  verificado inteiro, sem ordem de publicação.
- **Documentação:** o dossiê de contrato — `MODULE.md`, `README.md`, `USAGE.md`, `CHANGELOG.md`,
  `llms-full.txt` e licenças — vive dentro de `src/<nome>/`, junto ao código e à prova. No modelo
  MAIA, o módulo é a unidade de contexto, trabalho e verificação; nada disso se publica separadamente.
- **Consequência para quem consome:** uma linha no `Cargo.toml` e nenhuma expectativa sobre a
  ordem de publicação ou sobre versões internas.

## Documentação

| Tema | Referência |
|---|---|
| Resumo de uso | [`docs/usage/README.md`](docs/usage/README.md) |
| Contrato público | [`MODULE.md`](./MODULE.md) |
| Decisão da superfície única | [`ADR 0003`](docs/adr/0003-superficie-unica-publicacao.md) |
| Decisões registradas | [`docs/adr/`](docs/adr/) |
| Índice para agentes | [`llms.txt`](./llms.txt) |
| Contexto completo | [`llms-full.txt`](./llms-full.txt) |
| Publicação | [`docs/ops/publicacao.md`](docs/ops/publicacao.md) |
| Histórico de mudanças | [`CHANGELOG.md`](./CHANGELOG.md) |
| Contribuição | [`AGENTS.md`](./AGENTS.md) |
| Gate único de verificação | [`tools/verify.sh`](./tools/verify.sh) |

## Licença

Licenciado sob **MIT OR Apache-2.0** — uso livre, inclusive comercial, com atribuição.
