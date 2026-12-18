# Uso do commons-auy — resumo geral

O `commons-auy` não tem um propósito único: é o caminho canônico para o que é reutilizável entre as
libs AUY. Cada crate responde a uma pergunta estreita; compose-os, não os substitua por um
"framework" interno.

## Escolha o crate certo

|Crate|Pergunta que responde|Use quando|Não faz|
|---|---|---|---|
|[`diagnostic`](../../crates/diagnostic/USAGE.md)|Como uma falha é transportada?|Envelope de erro com código, mensagem, reprodução, dica e ordem fixa|I/O, redação de segredo, conformidade|
|[`operation`](../../crates/operation/USAGE.md)|Como a operação se chama?|`module.operation` único para span, log, tool e evento|Registry, autorização, rota|
|[`semantic`](../../crates/semantic/USAGE.md)|Qual é o significado?|Nó com `id/name/nature/value/lang`, projeções exaustivas|Renderização, acessibilidade de superfície|
|[`audit`](../../crates/audit/USAGE.md)|Quais regras falharam e em que ordem?|Achados ordenados por posição e ordem declarada|Definir as regras ou analisar a fonte|
|[`parity`](../../crates/parity/USAGE.md)|A saída migrou igual?|Bytes automáticos, DOM do consumidor, `Manual` explícito|Parser de DOM, promover manual a verde|
|[`spec`](../../crates/spec/USAGE.md)|A tabela gerada está em dia?|Cabeçalho `@generated` + SHA-256 do insumo|Parser TOML, schema do dono|
|[`cache`](../../crates/cache/USAGE.md)|Qual `Cache-Control` esta classe produz?|`Public`/`Private`/`NoStore` e revalidação|ETag, Vary, autorização|
|[`trust`](../../crates/trust/USAGE.md)|Quem responde por esta allowlist?|Dono, versão e gatilho validados|Conteúdo da allowlist, autorização|
|[`agent`](../../crates/agent/USAGE.md)|Como o agente nomeia partes e decisões?|Fragmentos, eventos, estados, ids opacos|Renderização, permissão, aplicação do efeito|
|[`telemetry`](../../crates/telemetry/USAGE.md)|Quanto tempo custou esta operação?|`auy_trace!`, `elapsed_ns`, A/B e ranking de gargalos|Subscriber em biblioteca, captura de argumentos|
|[`telemetry-otel`](../../crates/telemetry-otel/USAGE.md)|Como exportar spans via OTLP?|Feature `otlp`, Collector, sampler e `Guard` no root|Subscriber em biblioteca, backend direto|

## Composição típica

```rust
use diagnostic_auy::{Code, Diagnostic, DiagnosticInput, Message, Reproduce, Retryability, Severity};
use operation_auy::OperationId;
use telemetry_auy::auy_trace_result;

fn missing_asset() -> Result<Diagnostic, diagnostic_auy::Error> {
    auy_trace_result!(public, "router", "router.asset.missing", {
        let op = OperationId::try_new("router.asset.missing").expect("id válido");
        assert_eq!(op.as_str(), "router.asset.missing");
        Ok(Diagnostic::from_input(DiagnosticInput {
            code: Code::try_new("asset.missing")?,
            message: Message::try_new("Chave de asset ausente no manifesto.")?,
            reproduce: Reproduce::try_new("cargo test -p router-auy")?,
            hint: None,
            severity: Severity::Error,
            retryable: Retryability::No,
        }))
    })
}
```

O `OperationId` é a chave: o mesmo texto aparece no `code` do diagnóstico, no nome do span e no
toolname derivado. `agent-auy` usa o mesmo vocabulário para registrar a decisão humana; `trust-auy`
registra quem responde pela allowlist; `audit-auy` ordena os achados.

## Instrumentação e gargalos

Toda operação ou regra instrumentada emite um par `phase=enter|exit` com `elapsed_ns` em
`auy-<módulo>` (público) ou `auy-<módulo>.internal` (interno), sempre em `DEBUG`. Sem subscriber
que aceite `DEBUG`, nada é lido, alocado ou emitido. O root instala o subscriber; bibliotecas apenas
emitem. O harness de ranking usa somente a API de `telemetry-auy`, para não criar dependência de
crates ainda não publicados no `.crate`.

Para ver o ranking:

```sh
cargo test -p telemetry-auy --test bottlenecks -- --nocapture
cargo test -p telemetry-auy --test real_timing -- --nocapture
./tools/check_instrumentation.sh
```

## Estado da proposta

Os dez crates do layout registrado em
[`docs/design/03`](../design/03-transversais-entre-crates.md) existem e são instrumentados. O
adaptador `telemetry-otel-auy` completa a saída OTLP como décimo primeiro crate. A versão `0.1.0`
está fechada nesta revisão. Escopo incluído:

- `telemetry-auy`: `Field`, `PolicyFields`, `RedactionPolicy`, `Projected`, `Redacted`,
  `PseudonymKey`, `Pseudonym` e `Telemetry`, com allowlist, redação fail-closed e vetores HMAC.
- `telemetry-otel-auy`: feature `otlp` opt-in, `Config`, `Endpoint`, `Sampler`, `Guard`, exporter
  gRPC via Collector, sampler head e shutdown com timeout.
- `diagnostic-auy`: feature `diag-macro` com `diag_compile_error!`, provada por teste `trybuild`.
- `parity-auy`: harness de golden dev-only; `tools/golden.sh --bless` gera golden e sidecar.
- `spec-auy`: é ferramenta (`publish = false`), por decisão registrada — não é um gap.

Fora deste repositório: a migração dos consumidores (`html-auy`, `template-auy`, `css-auy`,
`router-auy`) acontece nos diffs daqueles repositórios.

## Verificação

```sh
./tools/verify.sh
```

Contrato do workspace: [`MODULE.md`](../../MODULE.md). Índice para agentes: [`llms.txt`](../../llms.txt)
e [`llms-full.txt`](../../llms-full.txt).
