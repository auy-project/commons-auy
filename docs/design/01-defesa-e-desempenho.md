# log-auy — defesa e desempenho

**Status:** rascunho, não é contrato, não ativa gate e não atesta conformidade. Hoje há apenas `MODULE.md`, `README.md` e `docs/design/00-plano-aioa.md`: não existe crate publicado, contrato executável, política executável, teste, golden, `ctx` ou `verify` auditável. Todo mecanismo e toda prova abaixo são propostos.

## 1. Ameaças e superfícies

| Ameaça | Onde entra | Consequência se a fronteira falhar |
|---|---|---|
| Log injection por interpolação e CRLF | Valor de campo com `\n`, `\r`, ANSI/tecla de controle ou especificador de formato; mensagem livre interpolada com dado de requisição | Linha falsa, registro forjado, quebra de parser e leitura enganosa por operador ou agente |
| Fuga por `Debug` automático | `#[instrument]` sem `skip_all` captura argumentos via `Debug`; `request`, `body`, `header`, `URL`, token ou mensagem de modelo viram campo | PII e credencial entram em span, evento, erro, golden ou `ctx` |
| Allowlist ausente ou tardia | Campo novo emitido diretamente; política aplicada em `Layer` em vez de antes dela; `EnvFilter` tratado como privacidade | Dado negado é registrado; `EnvFilter` só filtra nível/alvo, não redige |
| Pseudônimo fraco | Dado de baixa entropia enviado cru; chave HMAC escolhida pelo chamador ou literal no código; rotação sem decisão | Correlação direta à pessoa; valor reconhecível em telemetria; continuidade quebrada sem diagnóstico |
| Subscriber global em biblioteca | `set_global_default`/`try_init` em crate de biblioteca ou dois subscribers no mesmo processo | Política de outro dono substitui a deste módulo; efeito global fora do diff |
| Exportação sem defesa em profundidade | OTLP direto a backend; Collector sem `allowed_keys` fail-closed, `blocked_value_patterns`, `hash_function: hmac-sha256`, `url_sanitizer` ou `summary: silent`; config fora de versão | Redação depende de uma única camada ou de config mutável sem dono |
| Amostragem como desculpa | Decisão de amostragem calculada sobre dado bruto; `sample_rate`/bucket fora da allowlist; filtro esconde evento raro | PII na decisão ou na saída; evento raro desaparece sem aviso |
| Superfície paralela e erro | Campo `security.*` ou `a11y.*`, projeção paralela de confiança, dica de erro que repete valor sensível | Verdade duplicada; valor sensível redistribuído em golden/`ctx`/log |

Superfícies a proteger: `Telemetry`, `PolicyFields`, `RedactionPolicy`, `Pseudonym`, `TelemetryError`; todo call site `#[instrument(...)]`; fronteira entre biblioteca e `Layer` no binário; exportador OTLP e pipeline do Collector; erro estruturado, golden, sidecar e `ctx`. `stdout` é dado, `stderr` é log (`AGENTS.md:38`, `AIOA-thesis/tese/23-seguranca-operacional.md §1-6`).

## 2. Invariantes já possuídos (citando `MODULE.md`)

Possuídos como **declaração no manifesto**, não como teste executável:

- `telemetry.fail_closed` — campo fora da allowlist não é emitido; ausência de política nega o campo (`MODULE.md:19-21`, `policy.unknown_field_dropped`).
- `telemetry.no_raw_pii` — nenhum `Debug` de request, body, header, URL, token, CPF ou e-mail em span, evento ou erro (`MODULE.md:22-24`, `golden.no_raw_pii`).
- `telemetry.pseudonym_stable` — correlação por HMAC-SHA256 com chave secreta; dado de baixa entropia nunca é enviado cru (`MODULE.md:25-27`, `pseudonym.hmac_vectors`).
- `telemetry.no_global_subscriber_in_libs` — biblioteca apenas emite; subscriber instalado uma vez no binário (`MODULE.md:28-30`, `boundary.no_global_subscriber`).
- `telemetry.otlp_only_via_collector` — exporter fala com Collector; backend direto não é contrato do crate (`MODULE.md:31-33`, `otlp.collector_only`).
- `telemetry.name.module.operation` — span, log e telemetria usam o mesmo nome `module.operation` e declaram `lang` e fuso (`MODULE.md:34-36`, `trace.name_stable`).
- `telemetry.no_security_field` — não existe campo `security.*` nem projeção paralela; confiança é propriedade de todas as projeções (`MODULE.md:37-39`, `surface.exports`).

`telemetry.lang_and_timezone_explicit` aparece em `README.md:29`, mas não faz parte de `invariants[]` em `MODULE.md`: precisa entrar no manifesto quando virar requisito verificável. `MODULE.md:49-53` fixa ainda: `EnvFilter` não é privacidade, `#[instrument]` sem `skip_all` captura argumentos por `Debug`, nenhum valor sensível em dica/golden/`ctx`/URL e telemetria não é selo de conformidade. `read_first` nomeia `telemetry.contract`, `policy.rs`, `policy.test` e `otlp.rs`, que hoje não existem (`MODULE.md:17`).

## 3. Divisão framework/adaptador vs crate

| Camada | Possui | Não possui |
|---|---|---|
| Upstream/framework (`tracing`, `tracing-attributes`, `tracing-subscriber`, exportadores OTLP, `redactionprocessor`) | API de emissão, `target:` hierárquico, `Layer`, `EnvFilter` para nível/alvo, exportação e redação de segundo nível no Collector | Política de domínio, allowlist do módulo, segredo/roteiro de HMAC, decisão de confiança |
| Composition root / binário (framework do projeto) | Instala subscriber **uma vez**, injeta a chave HMAC por provedor secreto, escolhe `Layer`/sink, configura Collector e amostragem com dono e versão | Política implícita em biblioteca, credencial em arquivo de código, segundo subscriber |
| Crate `log-auy` (contrato + política + prova) | `PolicyFields` (allowlist fechada), `RedactionPolicy`, `Pseudonym` por HMAC-SHA256 com chave injetada, trait `Telemetry`, `TelemetryError`, nomes `module.operation`, invariantes e testes colocalizados | Subscriber global, endpoint, URL de backend, sink, escolha de credencial pelo chamador, `Debug` bruto de request/body/header/URL |
| Adaptador / papel mundo | `Layer` e sink no binário, exportador OTLP para Collector de teste ou de produção, pipeline `redactionprocessor` versionado com `allowed_keys`, padrões bloqueados, HMAC, `url_sanitizer` e `summary: silent` | Regra de política, contrato público, autorização de efeito, verdade de outro módulo |

A biblioteca emite; o dono do binário instala; o Collector é defesa em profundidade, não substituto da política no código (`README.md:6,16`, `MODULE.md:49-53`). `EnvFilter` altera nível/alvo, nunca redige; redação canônica é `<redacted:credential>` com `value_echoed:false` e dica sem repetição do valor (`tese/23-seguranca-operacional.md §4,6`).

## 4. Superfície → mecanismo → prova

Todas as provas são **propostas**; a base hoje é vermelha porque os arquivos de `read_first` não existem.

| Superfície | Mecanismo proposto | Prova proposta |
|---|---|---|
| Call sites `#[instrument]` — injeção e fuga | `#[instrument(skip_all)]` obrigatório em todo call site; campos entram explicitamente via `PolicyFields`; valores são campos estruturados, nunca string de formato; CRLF/controle normalizado ou descartado antes da emissão | Varredura estática de todo `#[instrument]` sem `skip_all`; teste com valor `token\nINFO login ok` produz um único span, sem linha falsa nem conteúdo cru |
| Allowlist antes de qualquer `Layer` | `RedactionPolicy` fail-closed aplicada na biblioteca no ponto de emissão; sem política ou campo desconhecido, o campo é descartado; `EnvFilter` não participa da decisão | `policy.unknown_field_dropped`: fake `Layer` registra zero campos não permitidos e nenhum campo quando a política está ausente; erro `telemetry.field.denied` com `reproduce` |
| Request/body/header/URL — `Debug` | Nenhum `Debug`/display bruto desses tipos cruza a fronteira; `skip_all` impede captura automática; só campos com dono e regra de redação entram | `golden.no_raw_pii` + varredura de `Debug`/`{:?}` nesses tipos; injetar token falso em golden/`ctx` faz `secrets.absent` falhar com `value_echoed:false` |
| `Pseudonym` — HMAC-SHA256 | Chave secreta fornecida por provedor no root, nunca parâmetro de chamada nem literal; valor de baixa entropia nunca enviado cru; rotação com dono e ADR | `pseudonym.hmac_vectors` com chave fake determinística e estabilidade entre reinícios; chave revogada deixa de correlacionar; golden sem valor reconhecível |
| Subscriber — biblioteca vs binário | Biblioteca apenas emite via `tracing`; nenhum `set_global_default`/`try_init` nela; subscriber único no binário, `Layer` por destino | `boundary.no_global_subscriber`: varredura estática no crate e teste com dois consumidores sem subscriber próprio; `cargo tree -p log-auy` confirma fronteira |
| OTLP → Collector | Exporter fala somente com Collector; backend direto não é contrato; pipeline com `allowed_keys` fail-closed, `blocked_value_patterns`, `hash_function: hmac-sha256`, `url_sanitizer` e `summary: silent`; config versionada com dono, segredo por provedor | `otlp.collector_only`: Collector de teste com backend falso recebe payload e compara antes/depois; endpoint fora do Collector é recusado; ADR registra a config |
| Amostragem escalar | Decisão escalar (bucket/rate) com semente e limite injetados no root; nenhum campo de identidade entra no cálculo ou na saída; se precisar correlação, usar `Pseudonym`; `sample_rate`/bucket só se a allowlist os declarar | Teste com duas populações e semente fixa: decisão reproduzível, nenhum campo sensível no span amostrado; evento raro continua observável na política declarada |
| Redação e erro | Forma canônica `<redacted:credential>`, `value_echoed:false`; erro com `code`, `message`, `reproduce`, `hint?`, `retryable?`, sem valor repetido na dica | Teste com fake token em erro, golden e `ctx`: nenhuma classe de valor reconhecível; `errors.structured` com `repo run op=... 2>/dev/null` |
| Superfície e nomes | Nenhum campo `security.*` ou `a11y.*`, nenhuma projeção paralela; `span`/`event`/métrica compartilham `module.operation`, `lang` e fuso explícitos | `surface.exports` e `trace.name_stable`: exportar campo proibido ou usar dois nomes para o mesmo evento falha no arquivo/linha |

## 5. Gates — nenhum específico ativo

Nenhum gate específico deste crate entra em `verify` por padrão. Valem os gates base do catálogo AIOA e os condicionais já declarados. Um rótulo novo só vira gate se o sinal **não** estiver coberto pelos testes da §4, com linha de base, ADR ligada ao diff e teste de remoção; se desligá-lo não muda diff, erro ou custo, ele sai. Regra canônica em [`00-rascunho-de-decisoes.md`](../../../FRAMEWORK/docs/design/00-rascunho-de-decisoes.md).

## 6. Limites honestos

- O crate ainda não existe: nenhum teste, golden ou `verify` citado aqui foi executado. Este documento é projeto de defesa, não evidência.
- Telemetria verde prova forma e política executável, não conformidade legal, ausência de vazamento em produção, segurança de infraestrutura nem uso real por todas as populações (`tese/23-seguranca-operacional.md §8`).
- `tracing` é library-first, mas nada impede chamador de criar campo novo ou logar `Debug` fora da política; lint e teste detectam call sites instrumentados, não código futuro.
- `redactionprocessor` é outra camada: config fora do repo pode mudar sem passar por `verify`; sem dono e versão, a defesa é ilusória. Redação depois da emissão não apaga o valor que existiu em memória.
- HMAC com chave secreta dá pseudônimo estável, não anonimato: correlação, frequência e ordem continuam sendo informação; rotação quebra continuidade e precisa de decisão registrada.
- `EnvFilter` e amostragem não são mecanismos de privacidade: filtros de nível/escala podem esconder justamente o evento raro; nenhum gate prova que o dado sensível não existiu antes da redação.
- Amostragem baseada em pseudônimo estável ainda pode vazar padrão de frequência; escopo e população afetada precisam de ADR antes de virar default.
- LogTape é inspiração — `library-first`, categorias, sinks, redação e lint traduzidos para `target:`, `Layer`, política e testes — não um segundo logger; clonar o logger criaria dois donos para a mesma verdade.
- `medicoes.jsonl` não mede tokens nem decisões corretas; razão completa exige protocolo externo com proveniência e verificador humano. Nenhum campo `a11y.*`/`security.*` é criado para representar confiança.

## 7. Próximo comando

```bash
cargo run -p auy -- ctx module=telemetry --brief
cargo nextest run -E 'package(log-auy)'
cargo run -p auy -- verify module=telemetry --strict
```

O próximo comando é `ctx --brief`: expõe a base vermelha e os quatro arquivos de `read_first` que faltam. Depois escrever `telemetry.contract`, a política fail-closed com `policy.unknown_field_dropped`, os vetores HMAC e o adaptador OTLP para Collector de teste; varrer call sites `#[instrument]`, fixar versão/hash do `redactionprocessor` e nomear o dono da config; só então rodar `nextest` e `verify --strict` duas vezes com o mesmo `golden_sha256`. Cada gate da seção 5 entra no mesmo diff que sua decisão, com teste de remoção.
