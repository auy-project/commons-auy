# commons-auy

Um único crate Rust publicado: contratos tipados e reutilizáveis entre as libs AUY. Cada contrato
vive em um namespace (`commons_auy::agent`, `::audit`, `::cache`, `::diagnostic`, `::operation`,
`::parity`, `::semantic`, `::spec`, `::telemetry`, `::telemetry_otel` e `::trust`).

```toml
[dependencies]
commons-auy = "0.1.0"
```

```rust
use commons_auy::diagnostic::{Code, Diagnostic, DiagnosticInput, Message, Reproduce, Retryability, Severity};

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

## Comece por aqui

- [Resumo de uso](docs/usage/README.md) — qual namespace usar e como compor.
- [Índice para agentes](llms.txt) · [Contexto completo](llms-full.txt).
- [Contrato do crate](MODULE.md) e [decisões registradas](docs/adr/).

Os diretórios em `crates/` guardam apenas documentação de contrato; nenhum deles é publicado.
Verificação: `./tools/verify.sh`. Licença: Apache-2.0 OU MIT.
