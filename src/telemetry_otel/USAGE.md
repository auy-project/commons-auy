# commons_auy::telemetry_otel — guia de uso

Liga a instrumentação `auy_trace!` ao OpenTelemetry sem colocar subscriber ou exporter em biblioteca. A telemetria só sai do processo quando o root chama `init` com um endpoint de Collector.

## Quando usar

- Para exportar spans AUY para um Collector OTLP/gRPC em produção.
- Para medir gargalos com `RUST_LOG=auy-diagnostic=debug,auy-router=debug` e ver os spans no backend configurado no Collector.
- Para desligar telemetria sem mudar código: basta não configurar `OTEL_EXPORTER_OTLP_ENDPOINT`.

## Instalação

```toml
[dependencies]
commons-auy = { version = "0.1.0", features = ["otlp"] }
```

A feature `otlp` é opt-in. Sem ela, `init` não existe e nenhuma dependência de export é linkada.

## Caminho correto

```rust
use commons_auy::telemetry_otel::{Config, Error, Guard};

fn main() -> Result<(), Error> {
    let config = Config::from_env()?;
    let guard: Guard = commons_auy::telemetry_otel::init(config)?;
    // ... aplicação ...
    guard.shutdown()
}
```

`init` deve ser chamado uma única vez, no root. Com endpoint ausente, devolve `Guard::Disabled` e nada é instalado.

## Configuração lida pelo root

|Variável|Uso|Regra|
|---|---|---|
|`OTEL_EXPORTER_OTLP_ENDPOINT`|Destino do Collector|`https://` ou loopback `http://` explícito|
|`OTEL_SERVICE_NAME`|`service.name`|Padrão `auy`|
|`OTEL_RESOURCE_ATTRIBUTES`|`service.name`, `service.version`, `deployment.environment.name`|Outras chaves são descartadas|
|`OTEL_TRACES_SAMPLER`|`parentbased_always_on` (padrão) ou `parentbased_traceidratio`|Conjunto fechado|
|`OTEL_TRACES_SAMPLER_ARG`|Taxa em `[0,1]`|Obrigatória somente com `traceidratio`|
|`RUST_LOG`|Filtro de spans|Sem valor, usa `auy=debug`|

`OTEL_EXPORTER_OTLP_HEADERS` é lido pelo builder do exporter, nunca copiado para `Config`, `Debug` ou erro. O backend final é escolhido no Collector, não aqui.

## Integração

O subscriber converte spans `auy-<módulo>` em spans OTel. O nome `module.operation` vem de `commons_auy::operation`; `elapsed_ns`, `outcome` e `variant` vêm de `commons_auy::telemetry`. Nenhum argumento é capturado por `Debug`.

## Verificação

```sh
cargo test -p commons-auy --all-features
cargo test -p commons-auy --no-default-features
./tools/verify.sh
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
