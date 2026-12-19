# commons_auy::agent — guia de uso

Vocabulário fechado da interface de agente: fragmentos, eventos de stream, estado de ferramenta,
decisão e desfecho de confirmação, além dos ids opacos `ToolId` e `ConfirmationId`.

## Quando usar

- Para nomear a parte da interface que um evento de stream pede para regenerar.
- Para trocar estado de ferramenta e decisão de confirmação entre html, template e router sem criar
  enums paralelos.
- Para validar ids opacos vindos do adaptador.

Não use para renderizar, registrar tools, autorizar, autenticar pessoas ou aplicar efeitos.

## Instalação

```toml
[dependencies]
commons-auy = "0.1.0"
```

## Caminho correto

```rust
use commons_auy::agent::{AgentFragment, AgentStreamEvent, ConfirmationDecision, ToolId};

let tool = ToolId::try_new("search")?;
assert_eq!(tool.as_str(), "search");

for event in AgentStreamEvent::ALL {
    let _: AgentFragment = event.fragment();
}
assert_eq!(AgentStreamEvent::Tool.fragment(), AgentFragment::ToolCard);
assert_eq!(ConfirmationDecision::Accept.as_str(), "accept");
```

Todo evento mapeia para um fragmento existente; um evento novo sem braço no `match` não compila.
Ids são opacos e têm alfabetos distintos: `ToolId` aceita `[A-Za-z0-9_-]`; `ConfirmationId` aceita
`[A-Za-z0-9._:-]`. Ambos até 64 bytes. Decisão de confirmação não é autorização.

## Integração

- `commons_auy::operation` fornece `module.operation`; o adaptador deriva `ToolId`.
- `commons_auy::diagnostic` transporta falha de id inválido.
- `commons_auy::telemetry` instrumenta os construtores e validadores em `auy-agent`.

## Invariantes verificadas

`agent.event_names_fragment` · `agent.fragments_closed` · `agent.confirmation_id_closed` ·
`agent.tool_id_closed` · `agent.error_envelope`.

## Não fazer

- Não representar confirmação como `bool`.
- Não reutilizar o alfabeto de um id no outro.
- Não derivar autorização da presença de `ConfirmationDecision`.
- Não criar enum paralelo na view ou no adaptador.

## Verificação

```sh
cargo test -p commons-auy
cargo clippy -p commons-auy --all-targets -- -D warnings
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
