---
id: commons
token: crate
name: Commons AUY
owner: st-all-one
context:
  token: commons.crate
adoption: critical
summary: Único crate publicado da família AUY; os contratos reutilizáveis são namespaces dele, não crates independentes.
public:
  contracts:
    - agent::AgentFragment
    - agent::AgentSpeaker
    - agent::AgentStreamEvent
    - agent::AgentToolState
    - agent::ConfirmationDecision
    - agent::ConfirmationId
    - agent::ConfirmationOutcome
    - agent::Error
    - agent::IdReason
    - agent::ToolId
    - audit::Error
    - audit::Finding
    - audit::Report
    - audit::RuleId
    - audit::Severity
    - cache::CacheClass
    - diagnostic::Code
    - diagnostic::CodeReason
    - diagnostic::Diagnostic
    - diagnostic::DiagnosticInput
    - diagnostic::DiagnosticList
    - diagnostic::Error
    - diagnostic::Hint
    - diagnostic::Message
    - diagnostic::Reproduce
    - diagnostic::Retryability
    - diagnostic::Severity
    - diagnostic::TextReason
    - diag_compile_error!
    - operation::Error
    - operation::IdReason
    - operation::ModuleName
    - operation::OperationId
    - parity::ParityMode
    - parity::ParityOutcome
    - parity::ParityReport
    - parity::first_difference
    - semantic::Alternative
    - semantic::AlternativeKind
    - semantic::Error
    - semantic::Field
    - semantic::Lang
    - semantic::Media
    - semantic::Nature
    - semantic::NodeId
    - semantic::Projection
    - semantic::ProjectionKind
    - semantic::SemanticNode
    - semantic::SemanticNodeInput
    - semantic::Status
    - semantic::TextReason
    - spec::Error
    - spec::GeneratedTable
    - spec::GENERATED_MARKER
    - spec::digest
    - telemetry::Telemetry
    - telemetry::Field
    - telemetry::PolicyFields
    - telemetry::Projected
    - telemetry::RedactionPolicy
    - telemetry::Redacted
    - telemetry::Pseudonym
    - telemetry::PseudonymKey
    - telemetry::PseudonymError
    - telemetry::Clock
    - auy_trace!
    - auy_trace_result!
    - telemetry_otel::Config
    - telemetry_otel::Endpoint
    - telemetry_otel::Sampler
    - telemetry_otel::Guard
    - telemetry_otel::Error
    - telemetry_otel::init
    - trust::Error
    - trust::Owner
    - trust::PolicyRecord
    - trust::TextReason
  events: []
data:
  tables: []
  migrations: []
commands:
  test: make test
  verify: ./tools/verify.sh
read_first: [MODULE.md, README.md, Cargo.toml, tools/verify.sh, docs/usage/README.md, docs/ops/publicacao.md, docs/adr/0003-superficie-unica-publicacao.md]
invariants: []
---

# Commons AUY

> **Estado:** `commons-auy` `0.1.0` é o único produto publicado; é a primeira publicação, sem
> baseline semver anterior. Camada: C3 (`adoption: critical`). O sinal do crate é
> `./tools/verify.sh` (`--json` devolve o envelope; `--strict` trata `not_measured` como falha).
> O que não foi medido é listado, nunca contado como verde. CI: `.github/workflows/ci.yml`;
> publicação local em `docs/ops/publicacao.md`, sem depender de CI.

## A frase de forma

Contratos puros entram como namespaces de uma única superfície → um gate único verifica o crate →
sai um único `.crate`, `commons-auy`, com um nome e uma versão para o consumidor.

## Fronteira

|Responsabilidade|Dono|Não faz|
|---|---|---|
|Contrato do crate publicado e gate único|este `MODULE.md`|Não define regra de domínio dos namespaces|
|Documentação de cada namespace|`crates/<nome>/MODULE.md`|Não publica crate próprio e não duplica metadado da raiz|
|Política de telemetria e redação|`crates/telemetry/MODULE.md`|Não instala subscriber em biblioteca|

Os diretórios sob `crates/` são documentação de contrato: `MODULE.md`, `README.md`, `USAGE.md`,
`CHANGELOG.md`, `llms-full.txt` e licenças. O código vive em `src/<nome>/` e os testes de
integração em `tests/`. O cliente depende somente de `commons-auy`; os itens de cada contrato são
alcançados por `commons_auy::<namespace>::`.

## Superfície pública

Os namespaces são `agent`, `audit`, `cache`, `diagnostic`, `operation`, `parity`, `semantic`,
`spec`, `telemetry`, `telemetry_otel` e `trust`; a lista completa está em `public.contracts` acima
e em cada `crates/<nome>/MODULE.md`. As macros `auy_trace!`, `auy_trace_result!` e
`diag_compile_error!` são exportadas na raiz do crate (a última só com `diag-macro`);
`telemetry_otel::init` só com `otlp`.
Features: `default = []`, `diag-macro` e `otlp`. Nenhum outro nome de crate é apresentado ao
consumidor como dependência.

## Como mudar

- Novo namespace: código em `src/<nome>/`, testes de integração em `tests/` e documentação em
  `crates/<nome>/`; não se cria `Cargo.toml` nem entrada em `members`.
- Novo item público: entra na lista `public.contracts` do `MODULE.md` raiz e do namespace, com o
  mesmo nome; mudança de contrato de primeira publicação ainda não tem baseline.
- Novo gate: preencher sinal, linha de base, erro acionável, população, ADR e teste de remoção;
  declarar `not_measured` quando não roda.
- Mudança de lint: alterar `[workspace.lints]` na raiz (canônico em
  `project-guidelines/templates/lints.toml`), nunca em um módulo.

## Gates

`./tools/verify.sh` é o caminho único: fmt, clippy (com e sem features), testes (com e sem
features), instrumentação, OTLP, golden de paridade, política de dependências, rustdoc, typos,
identidade de manifesto e tamanho de arquivo. `--json` devolve o envelope e `--strict` trata
`not_measured` como falha. Gates que dependem de ferramenta ausente, rede ou serviço externo
continuam `not_measured`, sem verde implícito.

`api.semver` começa em `0.1.0`: esta é a primeira publicação, portanto não há versão anterior com
a qual comparar a API. Depois do release, o baseline passa a existir e a comparação semver entra
no gate. A decisão da superfície única está em `docs/adr/0003-superficie-unica-publicacao.md`.

## Não fazer

- Não publicar diretório de `crates/` como crate: o único comando é
  `cargo publish -p commons-auy --locked`.
- Não apresentar dependência de caminho ou nome de módulo interno ao consumidor.
- Não criar segundo gate: `./tools/verify.sh` é o caminho único.
- Não aceitar `unwrap`, `expect`, `panic`, indexação ou cast no código de biblioteca.
- Não transformar `not_measured` em verde.
