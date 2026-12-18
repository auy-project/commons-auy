# log-auy — integração profunda com IA

> **Estado:** proposta de desenho. Não é contrato, não ativa gate, não autoriza release.
> **Norma:** [`../../crates/telemetry/MODULE.md`](../../crates/telemetry/MODULE.md) e `../../../AIOA-thesis/tese/`; em divergência, o
> `MODULE.md` prevalece.
> **Documento de conjunto:** [`../../../FRAMEWORK/docs/design/07-integracao-ia-profunda.md`](../../../FRAMEWORK/docs/design/07-integracao-ia-profunda.md).

## 1. O que este crate possui neste elo

Política de telemetria e redação sobre `tracing`, com exportação OTLP via Collector. Em IA, é ele
que decide o que uma execução de agente **pode deixar rastro** — e o default é negar.

Invariantes do manifesto usadas aqui: `telemetry.fail_closed`, `telemetry.no_raw_pii`,
`telemetry.pseudonym_stable`, `telemetry.no_global_subscriber_in_libs`,
`telemetry.otlp_only_via_collector`, `telemetry.name.module.operation`, `telemetry.no_security_field`
([`../../crates/telemetry/MODULE.md:19-37`](../../crates/telemetry/MODULE.md)).

## 2. O que nunca entra em span, evento ou erro

| Valor | Por quê | Alternativa |
|---|---|---|
| prompt do sistema ou do usuário | instrução + PII + segredo de negócio | `prompt_ref` por hash |
| resposta completa do modelo | PII, conteúdo de terceiro, dado não confiável | `output_hash` + `finish_reason` |
| documento recuperado / chunk | poisoning e vazamento de tenant | `hit_count`, `source_ref` pseudônimo |
| argumentos crus de ferramenta | podem conter token, caminho, e-mail | `operation_id` + `input_hash` |
| embedding / vetor | reconstrói conteúdo aproximado | `schema_version`, `dimension` |
| mensagem de usuário | PII e conteúdo sensível | `lang`, `message_len_bucket` |
| token, cookie, header, URL crua | credencial e identificador | `Pseudonym(HMAC)` |
| `Debug` de request/body | captura tudo acima | `#[instrument(skip_all)]` + allowlist |

## 3. Campos propostos para trilha de agente

Todos numéricos, enum fechado ou pseudônimo. Nenhum é conteúdo livre.

```text
agent.run_id          pseudônimo HMAC (nunca id do provedor)
agent.step            inteiro
model.id_hash         hash do artefato de modelo, não o nome comercial
model.finish          enum fechado
usage.input_tokens    inteiro
usage.output_tokens   inteiro
cost.micros           inteiro, moeda declarada
operation.id          token canônico do registro
retrieval.hit_count   inteiro
retrieval.channel     enum fechado
confirmation.state    enum fechado
confirmation.effect   EffectClass
outcome               enum fechado
lang / tz             explícitos
```

Campo fora da allowlist **não é emitido**: ausência de política nega. `EnvFilter` não é mecanismo de
privacidade; ele filtra nível e alvo, não redige.

## 4. Correlação e replay

O `run_id` é pseudônimo estável por HMAC-SHA256 com chave secreta. Dado de baixa entropia (e-mail,
CPF, id sequencial) nunca é enviado cru, nem mesmo em hash sem chave.

A política de execução é **selada na trilha**. Replay lê a política selada; a política corrente não
substitui a antiga. Uma execução de agente precisa poder ser reconstruída sem reexecutar efeito e sem
reler conteúdo sensível.

## 5. Ameaças e provas

| Ameaça | Mecanismo | Prova proposta |
|---|---|---|
| Prompt com PII no span | allowlist + `skip_all` | golden sem PII; campo desconhecido descartado |
| Correlação reversível | HMAC com chave | vetores de teste HMAC; sem valor cru |
| Truncamento silencioso | campo ausente vs. campo vazio distinguíveis | envelope declara `dropped` |
| Collector como única defesa | política no código antes do Collector | remover Collector não muda o que sai do processo |
| Replay com política nova | política selada | `policy.mismatch` ao divergir |
| Custo como texto livre | `cost.micros` inteiro | tipo no schema do campo |

## 6. Gates

Nenhum gate novo. `secrets.absent` já cobre golden/`ctx` com CLI; os sinais de telemetria são cobertos
pelos testes de política do módulo. Um gate `trace.no_content` só entra com incidente ou medição,
ADR ligada ao diff e teste de remoção.

## 7. Limites honestos

- Telemetria não é auditoria de conformidade nem prova de uso real.
- Redação reduz exposição; não garante anonimato contra correlação externa.
- O Collector é uma camada adicional, não a causa da segurança.
- Métrica de custo depende de provedor e tabela de preço corretas no root.

## 8. Próximo comando

```bash
cargo run -p auy -- ctx module=telemetry --brief
cargo nextest run -E 'package(log-auy)'
cargo run -p auy -- verify module=telemetry --strict
```
