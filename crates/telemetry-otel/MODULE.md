---
id: telemetry-otel
token: exporter
name: Adaptador OTLP opcional
owner: auy-log
adoption: critical
context:
  token: telemetry.otel
summary: Exporta spans AUY via Collector com feature otlp opt-in; subscriber e configuração só no composition root.
public:
  contracts: [Config, Endpoint, Sampler, Guard, Error, init]
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
  context: cat crates/telemetry-otel/MODULE.md
read_first: [MODULE.md, src/telemetry_otel/mod.rs, src/telemetry_otel/config.rs, src/telemetry_otel/exporter.rs, tests/telemetry_otel_boundary.rs]
invariants:
  - id: otlp.collector_only
    rule: "O exporter fala somente com Collector; não há exporter de backend específico."
    test: otlp_collector_only
    oracle: derived
    counterexample: "exporter Jaeger embutido no adaptador"
  - id: otlp.endpoint_https_or_loopback
    rule: "Endpoint é https ou loopback explícito; request nunca escolhe destino."
    test: otlp_endpoint_validation
    oracle: derived
    counterexample: "http://collector.example:4317"
  - id: otlp.disabled_without_endpoint
    rule: "Sem endpoint, init devolve Guard::Disabled: nenhum subscriber, erro ou socket."
    test: otlp_disabled_guard_shuts_down_cleanly
    oracle: derived
    counterexample: "ausência de endpoint gera erro fatal"
  - id: otlp.no_global_subscriber_in_libs
    rule: "Somente exporter.rs pode instalar subscriber; config e guard nunca instalam."
    test: otlp_no_set_global_default_in_library_modules
    oracle: derived
    counterexample: "set_global_default em config.rs"
  - id: otlp.resource_allowlist
    rule: "Atributos de resource fora de service.name/version e deployment.environment.name são descartados."
    test: otlp_resource_attributes_are_allowlisted
    oracle: derived
    counterexample: "password enviado como atributo"
  - id: otlp.sampler_closed
    rule: "Sampler é parentbased_always_on ou parentbased_traceidratio em [0,1]."
    test: otlp_sampler_is_closed
    oracle: derived
    counterexample: "tail_sampling aceito silenciosamente"
  - id: otlp.shutdown_timeout
    rule: "Shutdown usa timeout de 5s e falha é reportada; nunca bloqueia indefinidamente."
    test: shutdown_reports_already_shutdown
    oracle: derived
    counterexample: "flush sem timeout"
---

# Adaptador OTLP opcional

> Este diretório é documentação de contrato do namespace `commons_auy::telemetry_otel` no crate publicado `commons-auy`; não é um crate publicável.

O namespace `commons_auy::telemetry_otel` é a única parte do crate autorizada a depender de `opentelemetry`, `opentelemetry-otlp`, `tracing-opentelemetry` e `tracing-subscriber`. Ainda assim, importá-lo não instala nada: `init` é uma chamada explícita do composition root.

## Como usar

```rust
use commons_auy::telemetry_otel::Config;

let config = Config::from_env()?;
let guard = commons_auy::telemetry_otel::init(config)?;
// ... ciclo de vida do processo ...
guard.shutdown()?;
# Ok::<(), commons_auy::telemetry_otel::Error>(())
```

A feature `otlp` é opt-in. Sem ela, `Config`, `Endpoint`, `Sampler`, `Guard` e `Error` continuam disponíveis e `init` não existe: o consumidor não paga exporter, subscriber nem runtime.

## Fronteira

- **Entra:** variáveis `OTEL_*` lidas pelo root, endpoint validado, atributos de resource permitidos e sampler fechado.
- **Não entra:** segredo em `Config`, escolha de destino por request, backend direto, subscriber em biblioteca, span com argumentos capturados.
- **Confiança:** o root valida configuração e instala; o Collector roteia, redige e entrega. O exporter não conhece o backend final.

## Como mudar

- Novo atributo de resource: entra na allowlist de `Config::from_values`, no `MODULE.md` e no teste `otlp_resource_attributes_are_allowlisted` no mesmo diff.
- Novo sampler: constante no enum `Sampler`, com valor e teste de fronteira; nunca string livre.
- Novo transporte: ADR ligada ao diff; o destino continua sendo o Collector.

## Não fazer

- Não chamar `init` em biblioteca, teste ou macro.
- Não expor header de autenticação em `Debug`, dica ou erro.
- Não aceitar `http://` para host remoto.
- Não substituir o Collector por backend direto.
- Não duplicar nome de span: a operação vem de `commons_auy::operation` e a telemetria de `commons_auy::telemetry`.
