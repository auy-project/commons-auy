---
id: agent
token: fragment
name: Vocabulário de agente
owner: st-all-one
context:
  token: agent.fragment
adoption: critical
summary: Conjuntos fechados da interface de agente (fragmento, evento de stream, estado de ferramenta, decisão e desfecho de confirmação) com ids opacos validados.
roles:
  contract:
    - src/agent/mod.rs
    - src/agent/vocabulary.rs
    - src/agent/confirmation_id.rs
    - src/agent/tool_id.rs
    - src/agent/error.rs
  proof:
    - src/agent/vocabulary.test.rs
    - src/agent/confirmation_id.test.rs
    - src/agent/tool_id.test.rs
public:
  contracts:
    - AgentFragment
    - AgentSpeaker
    - AgentStreamEvent
    - AgentToolState
    - ConfirmationDecision
    - ConfirmationId
    - ConfirmationOutcome
    - Error
    - IdReason
    - ToolId
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
read_first: [MODULE.md, src/agent/mod.rs, src/agent/vocabulary.rs, src/agent/confirmation_id.rs]
invariants:
  - id: agent.event_names_fragment
    rule: "Todo evento de stream mapeia para um fragmento existente."
    test: every_event_names_a_fragment
    oracle: derived
    counterexample: "evento novo sem braço no match"
  - id: agent.fragments_closed
    rule: "Os tokens dos conjuntos fechados são estáveis e únicos."
    test: fragment_tokens_are_stable
    oracle: derived
    counterexample: "dois fragmentos com o mesmo token"
  - id: agent.confirmation_id_closed
    rule: "Id de confirmação só existe em [A-Za-z0-9._:-], até 64 bytes."
    test: rejects_invalid_confirmation_ids
    oracle: derived
    counterexample: "a/b"
  - id: agent.tool_id_closed
    rule: "Id de ferramenta só existe em [A-Za-z0-9_-], até 64 bytes."
    test: rejects_invalid_tool_ids
    oracle: derived
    counterexample: "a.b"
  - id: agent.error_envelope
    rule: "Todo erro expõe código estável, saída de processo, reprodução e dica."
    test: error_exposes_envelope
    oracle: derived
    counterexample: "Error::code() vazio"
---

# Vocabulário de agente

> Este diretório é documentação de contrato do namespace `commons_auy::agent` no crate publicado `commons-auy`; não é um crate publicável.

O que html (atributos WebMCP e região viva), template (fragmentos e confirmação) e router
(projeção da superfície de IA) precisam dizer com as mesmas palavras: o conjunto fechado de
fragmentos, eventos, estados de ferramenta e decisões de confirmação, além dos ids opacos.

## Fronteira

- **Entra:** enums fechados com token estável, derivação evento → fragmento, ids validados.
- **Não entra:** renderização, registro de ferramentas, autorização, autenticação da pessoa,
  aplicação do efeito, região viva e acessibilidade (isso é do html).
- **Defesa em profundidade:** a pessoa confirma um efeito nomeado; o vocabulário não concede
  permissão. Quem valida identidade e aplica é o adaptador e o destino.

## Como mudar

- Novo fragmento/evento/estado: atualiza `ALL`, o token, o `match` e o golden de tokens no mesmo
  diff; um evento sem fragmento não compila.
- Novo id: declara alfabeto, limite e teste de recusa.

## Não fazer

- Não representar confirmação como `bool`.
- Não reutilizar o alfabeto de um id no outro: confirmação e ferramenta têm contratos distintos.
- Não derivar autorização da presença de um `ConfirmationDecision`.
- Não criar enum paralelo para o mesmo estado na view ou no adaptador.
