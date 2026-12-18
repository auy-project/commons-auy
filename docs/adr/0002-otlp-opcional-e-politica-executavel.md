# 0002 — Adaptador OTLP opcional e política executável de telemetria

**Status:** aceita e aplicada ao projeto `auy:commons-auy`.

## Gatilho

`project-guidelines/docs/05-observabilidade.md` exige OTLP via Collector, allowlist fail-closed,
pseudonimização HMAC e nenhum subscriber em biblioteca. O workspace entregava apenas
`auy_trace!`/`auy_trace_result!` e a costura `Clock`; o contrato do módulo `telemetry` declarava
`PolicyFields`, `RedactionPolicy`, `Pseudonym`, `Telemetry` e export OTLP como direção, sem
implementação.

## Pedido

Fechar os gaps sem transformar o núcleo em adaptador: a telemetria deve poder ser desligada por
configuração ausente, ligada por uma feature e instalada uma única vez no composition root.

## População afetada

Mantenedores dos crates AUY e operadores dos binários. Bibliotecas continuam sem subscriber; quem
roda o binário escolhe Collector, sampler e filtro.

## Oráculo

Derivado: MAIA `07-confianca` (fronteira de confiança), `project-guidelines/05` §1, §5, §6 e §8, e
os invariantes `telemetry.fail_closed`, `telemetry.no_raw_pii`, `telemetry.pseudonym_stable`,
`telemetry.no_global_subscriber_in_libs` e `telemetry.otlp_only_via_collector`.

## Contraexemplo

Um crate de biblioteca que chama `set_global_default`, lê `OTEL_*` na importação, aceita endpoint
`http://` remoto, envia e-mail cru como atributo ou exporta direto para Jaeger/Datadog. Todos devem
falhar em teste ou revisão.

## Alternativas reais

1. Colocar o exporter em `telemetry-auy` com feature `otlp`. Rejeitada: o módulo de contrato
   passaria a depender de SDK, subscriber e runtime, quebrando `boundary.imports`.
2. Deixar cada binário escrever sua própria inicialização. Rejeitada: duplicaria validação de
   endpoint, resource e sampler em cada consumidor — o oposto da ergonomia desejada.
3. Usar `#[instrument]` com captura automática. Rejeitada: captura argumentos por `Debug` e cria
   taxa paralela; a norma exige `auy_trace!` com `skip_all` implícito.
4. Criar `telemetry-otel-auy` com feature `otlp` opt-in, mantendo `telemetry-auy` como emissor e
   allowlist. Escolhida.

## Escolha

`telemetry-auy` passa a entregar `Field`, `PolicyFields`, `RedactionPolicy`, `Redacted`,
`PseudonymKey`, `Pseudonym` e `Telemetry`. `telemetry-otel-auy` concentra `Config`, `Endpoint`,
`Sampler`, `Guard`, `Error` e `init`, com `default = []` e `otlp = [...]`. O exporter usa gRPC
(`grpc-tonic`, sem `reqwest`) e fala somente com Collector. Sem endpoint, `init` devolve
`Guard::Disabled`; com subscriber já instalado, falha com `Error::SubscriberAlreadySet`.

Na mesma decisão, `diagnostic-auy` ganhou a feature `diag-macro` (`diag_compile_error!`) para levar
o envelope ao tempo de compilação, e `parity-auy` ganhou harness de golden dev-only com sidecar por
digest. Nenhum dos dois abre costura de runtime nem muda contrato publicado de outro módulo.

## Consequência

- Bibliotecas continuam a emitir spans `DEBUG` sem custo quando desligadas.
- O root passa a ter um único caminho curto: `Config::from_env()` → `init()` → `Guard::shutdown()`.
- Headers de autenticação não entram em `Config`, `Debug`, dica ou erro; o builder do exporter os lê
  do ambiente do root.
- Gates novos: `obs.otlp` e `parity.golden`. `verify --strict` continua com `not_measured` para itens
  que dependem de ferramenta ausente ou publicação, não para contratos implementados.

## Não provado

Que o overhead com subscriber e OTLP em lote esteja abaixo de 3% — isso exige bench com Collector
local e está fora deste diff. Que o Collector do operador faça a redação final esperada. Que a
feature `otlp` seja estável em todas as combinações de features de terceiros.

## Gatilho de reavaliação

Novo transporte OTLP, novo campo de resource, necessidade de métricas derivadas no adapter, ou
regressão medida acima do teto provisório de overhead.
