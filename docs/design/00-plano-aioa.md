# log-auy — plano AIOA

**Status:** rascunho, não é contrato.

## 1. Estado e critério de pronto para ser membro AIOA

- **Estado observado:** o diretório contém apenas `MODULE.md` e `README.md`; ambos declaram proposta de fase de desenho, sem crate publicado nem implementação. `MODULE.md` fixa `id: telemetry`, `token: span`, `owner: auy-log`, quatro contratos (`Telemetry`, `PolicyFields`, `RedactionPolicy`, `Pseudonym`) e sete invariantes. `read_first` nomeia `telemetry.contract`, `policy.rs`, `policy.test` e `otlp.rs`, que ainda não existem: não há hoje política executável, subscriber, pipeline de Collector, golden, `ctx` nem `verify` auditável.
- **Critério de membro:** agente sem memória responde as oito perguntas em no máximo cinco arquivos e `cargo run -p auy -- verify module=telemetry --strict` fica verde duas vezes seguidas com o mesmo golden (`AIOA-thesis/AGENTS.md:15-26`, `AIOA-thesis/AGENTS.md:182-193`, `AIOA-thesis/SKILL.md:14`).
- **Forma exigida:** um dono, um token, uma fronteira; contrato, caso de uso, mundo (há I/O no exportador/sink) e prova; `owner` é campo obrigatório e `token` único por `(id, token)` (`AIOA-thesis/AGENTS.md:28-43`, `AIOA-thesis/AGENTS.md:57`, `AIOA-thesis/SKILL.md:27-43`).
- **Natureza da fronteira:** não existe "logger auy": a API é `tracing`, library-first; o que o módulo possui é política fail-closed de campos, redação e correlação. Biblioteca emite; o subscriber é instalado uma vez no binário (`MODULE.md`, README, invariante `telemetry.no_global_subscriber_in_libs`).
- **Critério de decisão:** custo, exclusão e autoridade respondidos no diff — custo medido antes/depois, exclusão alterando contrato e gerador, autoridade em `invariants[]` com dono e gatilho (`AIOA-thesis/SKILL.md:17-25`).
- **Não é suficiente:** README citando LogTape ou `redactionprocessor`, `EnvFilter` como controle de privacidade, teste verde fora de `verify`, `#[instrument]` sem `skip_all`, promessa de conformidade.

## 2. O que precisa ser LEVANTADO

- **Dono/token/fronteira:** confirmar que `auy-log` é dono real da política e da jurisdição sobre o que pode ser emitido; confirmar unicidade de `(telemetry, span)` no registro; escrever a fronteira como "a biblioteca aceita `module.operation`, `PolicyFields`, `RedactionPolicy` e `Pseudonym`; não instala subscriber, não escolhe URL/arquivo de destino, não recebe segredo do chamador". Levantar quem é dono da configuração do Collector, que hoje está fora do crate.
- **Operações:** fechar registro com `span`, `event`, `pseudonymize`, `redact`/`validate_policy` (no máximo oito entradas); levantar entrada/saída/erro de cada uma, nomes estáveis `module.operation`, `lang` e fuso explícitos; levantar erros de política ausente, campo fora da allowlist, valor bloqueado e falha de exportação (`AIOA-thesis/SKILL.md:251-253`).
- **Portas/costuras:** relógio/id vem do `tracing` e é injetado, não chamado no caso de uso; integração intermodular é o contrato `Telemetry` consumido por outros módulos, nunca subscriber global; a terceira costura é o destino de exportação (`swap|fake|failure` para Collector/backend de teste) com `seam`, dono, gatilho e ADR (`AIOA-thesis/AGENTS.md:70`, `AIOA-thesis/SKILL.md:111-117`). `Layer`/sink pertence ao binário; chave HMAC vem de provedor secreto no composition root, não de parâmetro de chamada.
- **Dados e jurisdição:** levantar allowlist por operação, padrões bloqueados, formato de pseudônimo, política de rotação da chave e quem pode alterar cada item; levantar o pipeline do Collector (`redactionprocessor` com `allowed_keys` fail-closed, `blocked_value_patterns`, `hash_function: hmac-sha256`, `url_sanitizer`, `summary: silent`) como defesa em profundidade, não como substituto da política no código; esclarecer `data.tables: []` com `data.migrations: migrations/`. Nenhum campo `a11y.*` ou namespace `security.*`: confiança é propriedade de todas as projeções.
- **Populações e exclusão:** quem mantém o crate, quem lê spans/logs no Collector, quem integra `Telemetry`, e as pessoas cujos dados poderiam vazar; quem fica de fora: chamador que quer `Debug` bruto de request/body/header/URL/token/CPF/e-mail, biblioteca que instala subscriber global, exportador que fala direto com backend, quem usa `EnvFilter` como mecanismo de privacidade. A resposta altera contrato e gerador (`AIOA-thesis/SKILL.md:21-22`, `AIOA-thesis/AGENTS.md:23-24`).
- **Meios de uso:** levantar como a mesma verdade é percebida, operada, compreendida e verificada por macros `tracing` na biblioteca, `Layer` no binário, CLI de registro fechado, política em JSON, pipeline do Collector e golden/trace; um meio não pode ser o único (`AIOA-thesis/AGENTS.md:21-24`). Todo `#[instrument(...)]` precisa de `skip_all`; `stdout` é dado e `stderr` é log (`AIOA-thesis/AGENTS.md:38`).
- **Fronteira de confiança:** levantar que linha de log, URL, header, corpo, mensagem de modelo e descritor externo são dados, nunca instrução; allowlist define o que pode virar autoridade de telemetria, redação acontece antes da primeira projeção com `<redacted:credential>` e `value_echoed:false` (`AIOA-thesis/AGENTS.md:154-161`). Contrato nomeia, adaptador valida, destino autoriza por requisição (`AIOA-thesis/AGENTS.md:40`). Erro com `code`, `message`, `reproduce`, `hint?`, `retryable?`; sem URL livre, caminho livre, credencial escolhida pelo chamador ou ferramenta aberta (`AIOA-thesis/AGENTS.md:39`).
- **Bibliotecas upstream:** levantar versões, licenças, hashes/commits e compatibilidade de `tracing`, `tracing-subscriber`, `tracing-attributes`, exportadores OTLP/OpenTelemetry para Rust e `opentelemetry-collector-contrib` (`redactionprocessor`). Levantar as lições de LogTape — `library-first`, categorias hierárquicas, sinks extensíveis, redação e lint de call sites — mapeadas para `target:`, `Layer`, política e testes/lint do repo: inspiração, sem clonar logger (`README.md:7-9`).
- **Orçamentos:** levantar linha de base para ≤5 arquivos, `repo ctx module=telemetry --brief` ≤12.288 bytes, `ctx` <1 s, teste em segundos, `verify --strict` <60 s, três costuras, duas execuções idênticas e golden sem secreto, PII, timestamp gerado, trace id aleatório ou chave HMAC (`AIOA-thesis/AGENTS.md:172-180`, `AIOA-thesis/SKILL.md:241-253`).

## 3. O que precisa ser INVESTIGADO

- **Experimentos:** comparar `#[instrument]` padrão contra `#[instrument(skip_all)]` e medir quais argumentos vazam; enviar campo fora da allowlist e provar que é descartado antes de qualquer `Layer`; verdadeiro com allowlist ausente deve negar o campo (fail-closed); validar vetores HMAC conhecidos e estabilidade do pseudônimo entre reinícios com a mesma chave; provar que `EnvFilter` altera apenas nível/alvo, não redige; rodar pipeline OTel/OTLP até um Collector de teste com `redactionprocessor` e backend falso, comparando payload antes/depois; verificar ausência de subscriber global no crate; checar que nenhuma exportação contém `security.*` nem valor sensível; medir custo do lint de call sites (`skip_all`) e da validação de política.
- **Comandos:** `cargo nextest run -E 'package(log-auy)'`, `cargo run -p auy -- ctx module=telemetry --brief`, `cargo run -p auy -- verify module=telemetry --strict` (duas vezes), `cargo tree -p log-auy` para provar dependências, inspeção estática de todo `#[instrument]` sem `skip_all` e `cargo run -p auy -- gen --check` (`repo gen --check` no registro) para bytes do golden. Registrar base vermelha antes de implementar (`AIOA-thesis/AGENTS.md:74-85`); nenhum comando aqui atesta conformidade real.
- **Fontes primárias:** `AIOA-thesis/AGENTS.md:107-129` (gates), `AIOA-thesis/AGENTS.md:154-161` (confiança e redação), `AIOA-thesis/SKILL.md:190-200` (fronteira), `AIOA-thesis/SKILL.md:227-239` (ADR), documentação oficial de `tracing`, `tracing-attributes` (`#[instrument]`), exportadores OTel para Rust, README do `redactionprocessor` e LogTape. Toda fonte externa com URL/commit e data; doc de terceiro não substitui teste de vazamento.
- **Medições antes/depois:** número de campos emitidos com e sem allowlist, número de campos descartados, latência de validação, taxa de acerto do lint, bytes de `ctx`, tempo de `verify --strict` e hash do golden, com semente/configuração declaradas. Publicar instrumento, commit e população (`AIOA-thesis/AGENTS.md:193`); `medicoes.jsonl` não mede tokens nem decisões corretas (`AIOA-thesis/SKILL.md:274`).

## 4. O que precisa ser DECIDIDO

| Decisão | Opções | Recomendação | Dono | Gatilho observável | ADR |
|---|---|---|---|---|---|
| Onde vive a política | Só no Collector; só no código; código + Collector | Allowlist fail-closed no código, Collector como defesa em profundidade | `auy-log` | Campo bloqueado no Collector mas emitido pelo código, ou vice-versa | Obrigatória: cria/altera fronteira de confiança |
| Subscriber | Biblioteca instala; binário instala uma vez | Biblioteca library-first sem subscriber global; `Layer` no binário | `auy-log` + dono do binário | `set_global_default` em crate de biblioteca ou dois subscribers em processo | Obrigatória: costura/porta de telemetria |
| `#[instrument]` | Default; `skip_all` + allowlist | `skip_all` obrigatório; campos entram explicitamente via `PolicyFields` | `auy-log` | Qualquer call site que capture argumento via `Debug` | Obrigatória se afrouxar default seguro |
| Chave HMAC | Env var direta; parâmetro do chamador; provedor injetado no root | Provedor secreto injetado no composition root, nunca escolhido pelo chamador | `auy-log` + dono de segredos | Chave rotacionada sem rehearse ou valor sensível em golden | Obrigatória: nova costura/persistência de segredo |
| Formato de redação | Vazio; `<redacted:credential>`; valor original ofuscado | `<redacted:credential>` com `value_echoed:false`, sem repetir valor na dica | `auy-log` | Valor reconhecível em erro, golden, `ctx`, URL ou log | Obrigatória: muda contrato público de erro |
| Nome e contexto | Nome livre; `module.operation` com `lang` e fuso | `module.operation` estável, `lang` e fuso explícitos em toda projeção | `auy-log` | Mesmo evento com dois nomes ou horário sem fuso | Obrigatória: muda contrato/evento publicado |
| Exportação | OTLP direto ao backend; Collector com `redactionprocessor` | Só Collector; backend direto não é contrato do crate | `auy-log` + dono do Collector | Exportador com endpoint configurado fora do Collector | Obrigatória: porta/ destino externo |
| LogTape | Clonar logger; traduzir lições | Categorias via `target:`, sinks via `Layer`, redação via política + processor, lint via teste/checagem; sem novo logger | `auy-log` | Surge crate `logger` paralelo ou lint que só avisa | Obrigatória se introduzir padrão/DSL/gate |

- ADR é obrigatória quando a mudança abre costura além das três, cria porta de telemetria, altera contrato/evento, introduz DSL/gate/lint ou afrouxa default seguro (`AIOA-thesis/AGENTS.md:87`, `AIOA-thesis/SKILL.md:227-239`).
- Gate novo entra com sinal observável, erro acionável, população beneficiada, teste de remoção e linha de base; nenhum ID histórico sem catálogo (`AIOA-thesis/SKILL.md:225`).

## 5. Rascunho inicial do contrato

```rust
pub struct PolicyFields { /* allowlist fechada por module.operation */ }
pub struct RedactionPolicy {
    allowed_fields: &'static [&'static str],
    blocked: &'static [&'static str],
}
pub struct Pseudonym(String); // HMAC-SHA256 com chave secreta injetada; nunca dado bruto
pub trait Telemetry {
    fn span(&self, name: &'static str, fields: PolicyFields);
    fn event(&self, level: Level, code: &'static str, fields: PolicyFields);
}
pub trait PseudonymKey { fn hmac(&self, value: &str) -> Pseudonym; } // raiz fornece
```

- **Operações fechadas:** `span`, `event`, `pseudonymize`, `validate_policy`; fora do conjunto, `unmatched.error` com opções válidas e nunca ação padrão (`AIOA-thesis/AGENTS.md:157`).
- **Invariantes rascunho:** `telemetry.fail_closed` (`policy.unknown_field_dropped`), `telemetry.no_raw_pii` (`golden.no_raw_pii`), `telemetry.pseudonym_stable` (`pseudonym.hmac_vectors`), `telemetry.no_global_subscriber_in_libs` (`boundary.no_global_subscriber`), `telemetry.otlp_only_via_collector` (`otlp.collector_only`), `telemetry.name.module.operation` (`trace.name_stable`), `telemetry.no_security_field` (`surface.exports`), mais `telemetry.lang_and_timezone_explicit` do README. Todo invariante precisa de teste com nome comportamental no mesmo diff.
- **Golden rascunho** (gerado, nunca editado à mão; sem segredo, PII, timestamp ou trace id aleatório):

```json
{"span":"vector.search","lang":"pt-BR","tz":"UTC","policy":"telemetry.policy/1",
 "fields":{"subject":"hmac:fixture-vector-1","credential":"<redacted:credential>"},
 "value_echoed":false}
```

- **Envelope de erro rascunho:** `{"code":"telemetry.field.denied","message":"Campo fora da allowlist não foi emitido.","reproduce":"cargo nextest run -E 'package(log-auy)'","hint":"Inclua o campo na allowlist com dono e ADR; não repita o valor.","retryable":false}`. `code`, `message` e `reproduce` são obrigatórios; `hint` e `retryable` quando aplicáveis; nenhum valor sensível em dica, golden ou `ctx` (`AIOA-thesis/SKILL.md:137-152`).
- **Regras de superfície:** nenhum campo `a11y.*`, `security.*` ou modo paralelo; `semantic` é a base se houver superfície de produto, e `kind` novo sem projetor falha `semantic.exhaustive` (`AIOA-thesis/AGENTS.md:41`, `AIOA-thesis/AGENTS.md:131-152`).

## 6. Prova

- **Testes:** `cargo nextest run -E 'package(log-auy)'` com `policy.unknown_field_dropped`, `golden.no_raw_pii`, `pseudonym.hmac_vectors`, `boundary.no_global_subscriber`, `otlp.collector_only`, `trace.name_stable` e `surface.exports` colocalizados e nomeados por comportamento; `#[instrument(skip_all)]` verificado em cada call site (`AIOA-thesis/AGENTS.md:32-33`).
- **Único sinal de pronto:** `cargo run -p auy -- verify module=telemetry --strict` duas vezes seguidas, sem flake e com o mesmo `golden_sha256` (`AIOA-thesis/AGENTS.md:36`, `AIOA-thesis/AGENTS.md:182-193`). Gates base em ordem fixa: `manifest.valid`, `token.unique`, `surface.exports`, `boundary.imports`, `boundary.data`, `test.located`, `commands.live`, `verify.only_gate`, `ctx.always_verifies`, `index.fresh`, `gen.only_path`, `determinism.injected`, `errors.structured`, `dispatch.fail_loud`; `secrets.absent` entra se houver CLI e golden (`AIOA-thesis/AGENTS.md:107-129`).
- **Teste de remoção:** desligar cada gate tocado isoladamente e exigir mudança em diff, erro ou custo; remova o que nada muda (`AIOA-thesis/AGENTS.md:37`, `AIOA-thesis/AGENTS.md:84-86`). Injetar falha na política ausente, no HMAC e no Collector; confirmar que o caminho seguro é o único caminho possível.
- **Golden:** `golden/telemetry/<verbo>.json` e sidecar com exatamente oito chaves em ordem fixa — `format`, `generator`, `module`, `verb`, `contract_schema`, `input_fingerprint`, `marker`, `golden_sha256` — gerados por `repo gen`; `repo gen --check` compara bytes e golden nunca entra em `ctx` (`AIOA-thesis/AGENTS.md:164-170`).
- **Orçamentos:** medir `cargo run -p auy -- ctx module=telemetry --brief | wc -c` (≤12.288), tempo de `ctx` (<1 s), `verify --strict` (<60 s), arquivos (≤5) e costuras (≤3); duas execuções com mesmo golden; proveniência declarada (`AIOA-thesis/AGENTS.md:172-180`).

## 7. Limites honestos

- Telemetria verde prova forma e política executável, não conformidade legal, ausência de vazamento em produção nem uso real por todas as populações (`AIOA-thesis/SKILL.md:15`, `AIOA-thesis/AGENTS.md:202-202`).
- `tracing` é library-first, mas nada impede caller de criar campo novo ou logar `Debug` fora da política; o lint e o teste de remoção detectam o que foi instrumentado, não todo código futuro.
- `redactionprocessor` é outra camada: configuração fora do repo pode mudar sem passar por `verify`; o dono do Collector precisa ser nomeado e a config versionada para que a defesa não seja ilusória.
- HMAC com chave secreta dá pseudônimo estável, não anonimato; correlação, frequência e ordem ainda são informação. Rotação quebra continuidade; a decisão tem dono e gatilho em 4.
- Amostragem e filtros de nível podem esconder justamente o evento raro; `EnvFilter` não é mecanismo de privacidade e nenhum gate prova que o dado sensível não existiu em memória antes da redação.
- LogTape é inspiração: categorias, sinks, redação e lint são traduzidos para `target:`, `Layer`, política e testes; clonar o logger criaria dois donos para a mesma verdade e está fora deste módulo.
- `medicoes.jsonl` não mede tokens nem decisões corretas; razão completa exige protocolo externo com `git_sha`, `image_digest`, contador e verificador (`AIOA-thesis/AGENTS.md:180-181`).

## 8. Próximo comando e definição de pronto

```bash
cargo run -p auy -- ctx module=telemetry --brief
cargo nextest run -E 'package(log-auy)'
cargo run -p auy -- verify module=telemetry --strict
```

- **Próximo comando:** `ctx --brief` para expor a base vermelha; escrever `telemetry.contract`, a política fail-closed com teste `policy.unknown_field_dropped`, o vetor HMAC e o adaptador OTLP para Collector de teste antes de exigir `verify` verde. ADRs de 4 entram no mesmo diff das decisões, com comando de prova.
- **Definição de pronto:** oito perguntas respondidas em ≤5 arquivos; `MODULE.md` com `owner`, `token` e invariantes executáveis; contrato/caso de uso/mundo/prova presentes; library-first sem subscriber global em biblioteca; `#[instrument(skip_all)]` em todo call site; allowlist fail-closed e redação antes da primeira projeção; OTel/OTLP somente via Collector com `redactionprocessor`; três costuras no máximo; nenhuma ferramenta aberta nem campo `a11y.*`/`security.*`; erro estruturado; golden gerado e estável; orçamentos medidos; duas execuções de `verify --strict` verdes com o mesmo golden; limites nomeados com dono e próximo comando.
