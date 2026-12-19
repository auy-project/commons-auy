# Uso do commons-auy — resumo geral

`commons-auy` é o único crate publicado: um caminho canônico para o que é reutilizável entre as
libs AUY. Cada contrato é um namespace `commons_auy::<nome>`; use os namespaces, não os substitua
por um "framework" interno e não procure crates separados.

```toml
[dependencies]
commons-auy = "0.1.0"
```

## Escolha o namespace certo

|Namespace|Pergunta que responde|Use quando|Não faz|
|---|---|---|---|
|[`agent`](../../crates/agent/USAGE.md)|Como o agente nomeia partes e decisões?|Fragmentos, eventos, estados, ids opacos|Renderização, permissão, aplicação do efeito|
|[`audit`](../../crates/audit/USAGE.md)|Quais regras falharam e em que ordem?|Achados ordenados por posição e ordem declarada|Definir as regras ou analisar a fonte|
|[`cache`](../../crates/cache/USAGE.md)|Qual `Cache-Control` esta classe produz?|`Public`/`Private`/`NoStore` e revalidação|ETag, Vary, autorização|
|[`diagnostic`](../../crates/diagnostic/USAGE.md)|Como uma falha é transportada?|Envelope com código, mensagem, reprodução, dica e ordem fixa|I/O, redação de segredo, conformidade|
|[`operation`](../../crates/operation/USAGE.md)|Como a operação se chama?|`module.operation` único para span, log, tool e evento|Registry, autorização, rota|
|[`parity`](../../crates/parity/USAGE.md)|A saída migrou igual?|Bytes automáticos, DOM do consumidor, `Manual` explícito|Parser de DOM, promover manual a verde|
|[`semantic`](../../crates/semantic/USAGE.md)|Qual é o significado?|Nó com `id/name/nature/value/lang`, projeções exaustivas|Renderização, acessibilidade de superfície|
|[`spec`](../../crates/spec/USAGE.md)|A tabela gerada está em dia?|Cabeçalho `@generated` + SHA-256 do insumo|Parser TOML, schema do dono|
|[`telemetry`](../../crates/telemetry/USAGE.md)|Quanto tempo custou esta operação?|`auy_trace!`, `elapsed_ns`, A/B e ranking de gargalos|Subscriber em biblioteca, captura de argumentos|
|[`telemetry_otel`](../../crates/telemetry-otel/USAGE.md)|Como exportar spans via OTLP?|Feature `otlp`, Collector, sampler e `Guard` no root|Subscriber em biblioteca, backend direto|
|[`trust`](../../crates/trust/USAGE.md)|Quem responde por esta allowlist?|Dono, versão e gatilho validados|Conteúdo da allowlist, autorização|

## Composição típica

```rust
use commons_auy::diagnostic::{Code, Diagnostic, DiagnosticInput, Message, Reproduce, Retryability, Severity};
use commons_auy::operation::OperationId;

fn missing_asset() -> Result<Diagnostic, commons_auy::diagnostic::Error> {
    let operation = OperationId::try_new("router.asset.missing")?;
    assert_eq!(operation.as_str(), "router.asset.missing");
    Ok(Diagnostic::from_input(DiagnosticInput {
        code: Code::try_new("asset.missing")?,
        message: Message::try_new("Chave de asset ausente no manifesto.")?,
        reproduce: Reproduce::try_new("cargo test -p commons-auy")?,
        hint: None,
        severity: Severity::Error,
        retryable: Retryability::No,
    }))
}
```

O `OperationId` é a chave: o mesmo texto aparece no `code` do diagnóstico, no nome do span e no
toolname derivado. `commons_auy::agent` usa o mesmo vocabulário para registrar a decisão humana;
`commons_auy::trust` registra quem responde pela allowlist; `commons_auy::audit` ordena os achados.

## Instrumentação e gargalos

Toda operação ou regra instrumentada emite um par `phase=enter|exit` com `elapsed_ns` em
`auy-<módulo>` (público) ou `auy-<módulo>.internal` (interno), sempre em `DEBUG`. Sem subscriber
que aceite `DEBUG`, nada é lido, alocado ou emitido. O root instala o subscriber; os namespaces
apenas emitem.

Para ver o ranking:

```sh
cargo test -p commons-auy --test telemetry_bottlenecks -- --nocapture
cargo test -p commons-auy --test telemetry_real_timing -- --nocapture
./tools/check_instrumentation.sh
```

## Produto publicado

`commons-auy` `0.1.0` reúne os contratos antes separados em crates como namespaces de um único
crate. Os diretórios em `crates/` são documentação de contrato, não produtos independentes.
Features: `default = []`, `diag-macro` (`diag_compile_error!`) e `otlp` (exporter e
`telemetry_otel::init`). A decisão está em
[`docs/adr/0003`](../adr/0003-superficie-unica-publicacao.md); o desenho original em
[`docs/design/03`](../design/03-transversais-entre-crates.md) é histórico.

Fora deste repositório: a migração dos consumidores (`html-auy`, `template-auy`, `css-auy`,
`router-auy`) acontece nos diffs daqueles repositórios.

## Verificação

```sh
./tools/verify.sh
```

Contrato do crate: [`MODULE.md`](../../MODULE.md). Índice para agentes: [`llms.txt`](../../llms.txt)
e [`llms-full.txt`](../../llms-full.txt).
