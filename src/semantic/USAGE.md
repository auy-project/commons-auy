# commons_auy::semantic — guia de uso

A forma única de significado do MAIA: `id`, `name`, `nature`, `value`, `lang`, `status?` e
`alternative?`, com projeções derivadas do mesmo nó. Use quando html, css, template e router
precisam falar a mesma língua.

## Quando usar

- Para representar um valor com contexto semântico (money, date, text, media, group…).
- Para derivar `semantic`, `json`, `summary`, `trace`, `telemetry`, `visual`, `voice` e `cli` sem
  duplicar regra por superfície.
- Para manter `lang` explícito e alternativas por mídia quando o valor não é textual.

Não use para renderizar HTML/CSS, escapar markup, decidir acessibilidade de tela nem esconder PII:
o valor chega redigido; o nó valida forma.

## Instalação

```toml
[dependencies]
commons-auy = "0.1.1"
```

## Caminho correto

```rust
use commons_auy::semantic::{Nature, ProjectionKind, SemanticNode, SemanticNodeInput};

let node = SemanticNode::try_new(SemanticNodeInput {
    id: "invoice.total".into(),
    name: "Valor total".into(),
    nature: Nature::Money,
    value: "R$ 10,00".into(),
    lang: "pt-BR".into(),
    status: None,
    alternative: Vec::new(),
})?;

let json = ProjectionKind::Json.project(&node);
let summary = ProjectionKind::Summary.project(&node);
```

`id` começa com letra minúscula e usa `[a-z0-9_.-]`, até 128 bytes. `lang` é etiqueta BCP 47 (`pt-BR`,
`en`, `zh-Hans`). `Nature::Media` exige ao menos uma `Alternative`; `Status::can_transition_to`
só aceita as arestas declaradas no MAIA 06 §3.

A projeção `Telemetry` é escalar fechado ou nulo: nunca nome nem valor. Um `ProjectionKind` novo
sem braço no `match` não compila.

## Integração

- `commons_auy::operation` nomeia a operação que projeta; `commons_auy::diagnostic` carrega falhas de validação.
- `commons_auy::telemetry` instrumenta construtores, validadores, `project` e o projetor de JSON interno em
  `auy-semantic` / `auy-semantic.internal` — o JSON costuma ser o ponto mais caro.

## Invariantes verificadas

`semantic.contract_fields` · `semantic.lang_bcp47` · `semantic.media_alternative` ·
`semantic.projection_exhaustive` · `semantic.telemetry_no_pii` · `semantic.json_deterministic`.

## Não fazer

- Não criar `a11y.*` nem modo acessível paralelo.
- Não usar `HashMap` para alternativas: a ordem é a de declaração.
- Não representar estado só por cor/ícone/posição.
- Não incluir nome ou valor na telemetria.

## Verificação

```sh
cargo test -p commons-auy
cargo clippy -p commons-auy --all-targets -- -D warnings
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
