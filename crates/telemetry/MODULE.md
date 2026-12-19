---
id: telemetry
token: span
name: Política de telemetria e redação
owner: auy-log
adoption: critical
summary: Campos permitidos, instrumentação por função com elapsed_ns e A/B, pseudonimização e exportação OTLP via Collector sobre tracing, sem PII e sem subscriber em biblioteca.
public:
  contracts: [Telemetry, Field, PolicyFields, Projected, RedactionPolicy, Redacted, Pseudonym, PseudonymKey, PseudonymError, auy_trace!, auy_trace_result!, Clock]
  events: []
data:
  tables: []
  migrations: migrations/
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
  context: cat crates/telemetry/MODULE.md
read_first: [MODULE.md, src/telemetry/mod.rs, src/telemetry/telemetry.rs, tests/telemetry_bottlenecks.rs]
invariants:
  - id: telemetry.fail_closed
    rule: "Campo fora da allowlist não é emitido; ausência de política nega o campo."
    test: policy_unknown_field_dropped
  - id: telemetry.no_raw_pii
    rule: "Nenhum Debug de request, body, header, URL, token, CPF ou e-mail entra em span, evento ou erro."
    test: golden_no_raw_pii
  - id: telemetry.pseudonym_stable
    rule: "Correlação usa HMAC-SHA256 com chave secreta; dado de baixa entropia nunca é enviado cru."
    test: pseudonym_hmac_vectors
  - id: telemetry.no_global_subscriber_in_libs
    rule: "Bibliotecas apenas emitem eventos; o subscriber é instalado uma vez no binário."
    test: boundary_no_global_subscriber
  - id: telemetry.otlp_only_via_collector
    rule: "Exporter fala com Collector; backend direto não é contrato do crate."
    test: otlp_collector_only
  - id: telemetry.name.module.operation
    rule: "Span, log e telemetria usam o mesmo nome module.operation e declaram lang e fuso."
    test: trace.name_stable
  - id: telemetry.no_security_field
    rule: "Não existe campo security.* nem projeção paralela; confiança é propriedade de todas as projeções."
    test: surface_exports_no_security_field
  - id: telemetry.function_timing
    rule: "Toda função pública e toda interna com regra usa auy_trace!/auy_trace_result! com span name=op; elapsed_ns vem de Clock::now_ns() -> u64; com DEBUG off nada é lido ou alocado."
    test: obs.instrument.elapsed_ns
  - id: telemetry.targets
    rule: "Só os targets auy-<módulo> e auy-<módulo>.internal, sempre em DEBUG; um par enter/exit por chamada."
    test: obs.instrument.targets
  - id: telemetry.ab_variant
    rule: "A/B é variant enumerado neste MODULE.md e emitido como token &'static str; comparação de elapsed_ns é derivada no adapter via tracing-opentelemetry e Collector."
    test: obs.instrument.ab_variant
---

# Política de telemetria e redação

> Este diretório é documentação de contrato do namespace `commons_auy::telemetry` no crate publicado `commons-auy`; não é um crate publicável.


Implementados: `auy_trace!`, `auy_trace_result!`, `Clock`, `StdClock`, `set_clock`, `Field`,
`PolicyFields`, `RedactionPolicy`, `Projected`, `Redacted`, `PseudonymKey`, `Pseudonym` e
`Telemetry`, com testes de alvos, fases, A/B, custo zero, ranking de `elapsed_ns`, allowlist,
redação e vetores HMAC. O export OTLP vive no namespace `commons_auy::telemetry_otel`; este módulo
não instala subscriber e não lê configuração de ambiente.

## Allowlist e redação

`Field::ALL` é a allowlist executável: `phase`, `op`, `outcome`, `variant`, `elapsed_ns`,
`error.type`, `lang` e `status`. `PolicyFields` pode restringir o conjunto, nunca acrescentar um
campo arbitrário. `RedactionPolicy::project` descarta campo fora da allowlist e devolve `Redacted`
quando o valor tem aparência de e-mail, URL ou documento longo. `Redacted<T>` implementa `Debug` e
`Display` manuais e só entrega o valor por `into_inner`.

`PseudonymKey::try_new` recebe a chave secreta do composition root e `Pseudonym::new` calcula
HMAC-SHA256 sobre `value`. `Telemetry` concentra política e chave; `pseudonymize` devolve `None`
quando não há chave instalada. Nenhum tipo lê segredo do ambiente.

## Instrumentação por função

`auy_trace!` e `auy_trace_result!` são as estruturas canônicas de todos os namespaces AUY.
`auy_trace!(public, "modulo", "op", { ... })` emite em `target = "auy-<módulo>"`;
`auy_trace!(internal, ...)` emite em `auy-<módulo>.internal`. O sufixo é a válvula que evita debug
desgovernado: ligar só o target público mostra a superfície; ligar o interno acrescenta as funções
com regra. Para funções que devolvem `Result`, `auy_trace_result!` registra `outcome=ok|err` e
`error.type` quando há erro. Nível é sempre `DEBUG`, com par `phase=enter`/`phase=exit`, `op` e
`elapsed_ns`. `skip_all` é implícito: nenhum argumento é capturado por `Debug`. O span tem
`name = op`, que é o nome convertido em OTel por `tracing-opentelemetry`.

`elapsed_ns` vem de `Clock::now_ns() -> u64`, costura injetada no composition root com `set_clock`
uma única vez; `StdClock` é a implementação padrão. A macro consulta `tracing::enabled!` antes de
ler o relógio: sem subscriber, não há leitura, alocação nem evento. O adapter deriva
`<op>_seconds` e `<op>_total` por `variant` (`&'static str` declarado neste manifesto) e exporta via
Collector.

## Como mudar
- Novo campo: entra na allowlist com dono, população afetada e teste de redação antes de qualquer layer de saída.
- Novo sink: `Layer` no binário; biblioteca continua sem subscriber global.
- Nova regra do Collector: ADR com `allowed_keys`, padrões bloqueados e provedor de chave HMAC.

## Não fazer
- Não confiar em `EnvFilter` como mecanismo de privacidade: ele filtra nível/alvo, não redige.
- Não confiar em `#[instrument]` sem `skip_all`: o default captura argumentos via `Debug`.
- Não repetir valor sensível em dica de erro, golden, `ctx`, URL ou log.
- Não transformar telemetria em selo de conformidade ou prova de uso real.
