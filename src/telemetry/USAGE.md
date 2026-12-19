# commons_auy::telemetry — guia de uso

Instrumentação por função das libs AUY com `tracing`: span `DEBUG`, `elapsed_ns`, `outcome` e `variant`,
sem subscriber global em biblioteca. Use para medir operações e identificar gargalos com logs
estruturados.

## Estado atual do namespace

Implementado: `auy_trace!`, `auy_trace_result!`, `Clock`/`StdClock`/`set_clock`, testes de alvos,
fases, A/B, custo zero, ranking determinístico e medição com relógio real.

Também implementados: `Field`, `PolicyFields`, `RedactionPolicy`, `Projected`, `Redacted`,
`PseudonymKey`, `Pseudonym` (HMAC-SHA256) e `Telemetry`. O exporter OTLP pertence ao namespace
`commons_auy::telemetry_otel`, habilitado pela feature `otlp` no composition root.

## Quando usar

- Para instrumentar a função que possui a operação ou a regra — nunca o laço interno.
- Para distinguir superfície pública de interior com um único sufixo de alvo.
- Para comparar variantes A/B pelo mesmo `elapsed_ns` derivado da costura de relógio.

Não use para logar argumentos: as macros não capturam `Debug`. Não instale subscriber em biblioteca.

## Instalação

```toml
[dependencies]
commons-auy = "0.1.1"
```

## Caminho correto

```rust
use commons_auy::telemetry::{auy_trace, auy_trace_result};

pub fn compute(value: u32) -> u32 {
    auy_trace!(public, "demo", "demo.compute", { value + 1 })
}

pub fn parse(text: &str) -> Result<u32, ()> {
    auy_trace_result!(public, "demo", "demo.parse", {
        text.parse::<u32>().map_err(|_| ())
    })
}
```

- `public` → alvo `auy-<módulo>`; `internal` → `auy-<módulo>.internal`.
- Nível sempre `DEBUG`. Um par `phase=enter`/`phase=exit` por chamada, com `op`, `elapsed_ns`,
  `outcome` (`ok`/`err`) e `variant` quando declarado.
- `auy_trace!(..., variant = "control", { ... })` registra a dimensão A/B como token estático.
- Sem subscriber que aceite `DEBUG`, a macro não lê o relógio, não aloca e não emite nada.

## Costura de relógio

`StdClock` é o padrão. O composition root pode instalar outro uma vez, antes de qualquer
instrumentação:

```rust
use commons_auy::telemetry::{set_clock, Clock};

struct Fixed;
impl Clock for Fixed {
    fn now_ns(&self) -> u64 { 42 }
}
static FIXED: Fixed = Fixed;

set_clock(&FIXED);
```

## No binário

Instale o subscriber **uma vez** no binário/aplicação, nunca na biblioteca. Filtre por alvo:
`RUST_LOG=auy-diagnostic=debug` mostra a superfície; `auy-diagnostic.internal=debug` acrescenta o
interior. `tracing-opentelemetry` e o Collector derivam métricas de `<op>_seconds` e `<op>_total`.

## Prova de gargalo

```sh
cargo test -p commons-auy --test telemetry_bottlenecks -- --nocapture
cargo test -p commons-auy --test telemetry_real_timing -- --nocapture
```

O primeiro usa relógio determinístico e afirma que a operação marcada lenta lidera o ranking; o
segundo usa o relógio real e imprime os totais acumulados por operação.

## Não fazer

- Não criar target por função: só os dois níveis canônicos.
- Não capturar argumento por `Debug` nem logar PII no nome da operação.
- Não instalar `set_global_default` em teste paralelo; use dispatcher local.
- Não tratar política ausente como permissão: a allowlist é fail-closed.

## Verificação

```sh
cargo test -p commons-auy
cargo clippy -p commons-auy --all-targets -- -D warnings
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
