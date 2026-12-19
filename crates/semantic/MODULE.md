---
id: semantic
token: node
name: Nó semântico
owner: st-all-one
context:
  token: semantic.node
adoption: critical
summary: A mesma verdade com id, nome, natureza, valor, idioma, estado e alternativa, mais projeções derivadas com registro exaustivo.
roles:
  contract:
    - src/semantic/mod.rs
    - src/semantic/nature.rs
    - src/semantic/status.rs
    - src/semantic/lang.rs
    - src/semantic/alternative.rs
    - src/semantic/node.rs
    - src/semantic/projection.rs
    - src/semantic/error.rs
  proof:
    - src/semantic/lang.test.rs
    - src/semantic/node.test.rs
    - src/semantic/projection.test.rs
public:
  contracts:
    - Alternative
    - AlternativeKind
    - Error
    - Field
    - Lang
    - Media
    - Nature
    - NodeId
    - Projection
    - ProjectionKind
    - SemanticNode
    - SemanticNodeInput
    - Status
    - TextReason
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
read_first: [MODULE.md, src/semantic/mod.rs, src/semantic/node.rs, src/semantic/projection.rs, src/semantic/node.test.rs]
invariants:
  - id: semantic.contract_fields
    rule: "Id é token minúsculo validado; nenhum nó existe sem id, nome, natureza, valor e idioma."
    test: rejects_invalid_id
    oracle: derived
    counterexample: "Upper"
  - id: semantic.lang_bcp47
    rule: "Idioma é etiqueta BCP 47 válida."
    test: rejects_invalid_langs
    oracle: derived
    counterexample: "pt_BR"
  - id: semantic.media_alternative
    rule: "Natureza media exige ao menos uma alternativa."
    test: media_requires_alternative
    oracle: derived
    counterexample: "Nature::Media com alternativa vazia"
  - id: semantic.projection_exhaustive
    rule: "Todo ProjectionKind tem projetor; um kind novo sem braço não compila."
    test: every_kind_projects
    oracle: derived
    counterexample: "kind novo sem braço no match"
  - id: semantic.telemetry_no_pii
    rule: "A projeção de telemetria é escalar fechado ou nulo, nunca nome ou valor."
    test: telemetry_has_no_value
    oracle: derived
    counterexample: "Telemetry(\"R$ 10,00\")"
  - id: semantic.json_deterministic
    rule: "JSON é determinístico e escapa aspas e barras."
    test: json_is_deterministic_and_escapes
    oracle: derived
    counterexample: "duas projeções diferentes para o mesmo nó"
---

# Nó semântico

> Este diretório é documentação de contrato do namespace `commons_auy::semantic` no crate publicado `commons-auy`; não é um crate publicável.

A forma única de significado do MAIA 06 §3: `id`, `name`, `nature`, `value`, `lang`,
`status?` e `alternative?`. Este módulo é a definição canônica em Rust; html e css hoje têm
implementações próprias e devem convergir para ele.

## Fronteira

- **Entra:** enums fechados de natureza e estado, idioma BCP 47, alternativa por mídia,
  validação do nó e o registro de projeções.
- **Não entra:** renderização HTML, CSS, escaping de markup, acessibilidade de tela, política
  de destino. As projeções daqui são texto canônico e dados, não superfícies finais.
- **Defesa em profundidade:** o valor chega redigido; o nó valida forma, não sensibilidade.

## Como mudar

- Nova natureza ou estado: muda o MAIA primeiro; aqui, o enum, `ALL`, o token e o teste no
  mesmo diff.
- Nova projeção: atualiza `ProjectionKind`, `Projection`, o `match` e o teste de totalidade.
- Nova transição de estado: declara em `Status::can_transition_to` com o capítulo do MAIA.

## Não fazer

- Não criar modo acessível paralelo nem campo `a11y.*`: a semântica é o nó, não uma camada.
- Não usar `HashMap` para alternativas: a ordem é a de declaração.
- Não representar estado só por cor, ícone ou posição.
- Não incluir nome ou valor na telemetria.
