# commons-auy - transversais entre crates

**Status:** registro de levantamento e decisão, não é contrato. Feito em 2026-12-18 sobre o
código de `router-auy`, `html-auy`, `template-auy` e `css-auy`. O `commons-auy` foi decidido
multi-módulo e os candidatos foram implementados como crates em `commons-auy/crates/`, cada um com
`MODULE.md`; o gate do workspace é `./tools/verify.sh`.

> **Atualização:** a superfície única e a co-localização MAIA prevalecem: os dossiês de contrato
> vivem hoje em `src/<nome>/`, junto ao código e à prova. O layout `crates/` descrito abaixo é o
> registro histórico do levantamento.

## 1. Método

- **Critério de transversal:** o mesmo conceito, com a mesma responsabilidade, aparece em dois ou
  mais crates. Dependência comum (`serde`, `thiserror`, `trybuild`, `proptest`) não conta: isso é
  ecossistema, não contrato do AUY.
- **Como foi levantado:** leitura das fontes, contagem de ocorrências por crate e comparação de
  módulos homônimos. As contagens são ocorrências textuais, não linhas duplicadas; servem para
  localizar, não para orçar.
- **O que não conta:** estilo de documentação, nome de teste, comentário de proveniência.

## 2. O fato que muda a conta: o `html-auy` já é commons do `template-auy`

Antes de propor qualquer coisa, o estado observado:

- `template-auy/crates/template-auy/src/asset.rs` reexporta o plano de assets do `html-auy`.
- `template-auy/crates/template-auy/src/third_party.rs` reexporta `ExternalFrame`, `RenderPolicy`,
  `RenderRegistry`, `TrustedMarkup` do `html-auy`.
- `template-auy/crates/template-auy/src/prelude.rs` reexporta `SemanticNode` e `ProjectionKind` do
  `html-auy`.

Consequência: um commons útil fica **abaixo** do HTML, não ao lado dele. Mover para o commons algo
que depende de tipos HTML criaria ciclo ou arrastaria `html-auy` para uma camada inferior. O que o
`template-auy` já consome de `html-auy` deve continuar lá; o commons só ganha o que os dois (ou mais)
precisariam duplicar.

## 3. Mapa observado

|Conceito|`router`|`html`|`template`|`css`|
|---|---|---|---|---|
|Nó semântico e projeções|`src/projection.rs` (superfície de IA)|`src/semantic.rs`|consome via prelude|`src/semantic.rs`|
|Diagnóstico estruturado|`src/error.rs`|`macros-core/src/diagnostic.rs`|`macros-core/src/diag.rs`|`macros-core/src/lib.rs`, `src/error.rs`|
|Gate de terceiro e confiança|`src/untrusted.rs`|`src/third_party.rs`|reexporta `html`|`src/audit.rs` (CSS de terceiro)|
|Assets|`src/asset.rs`|`src/asset_plan.rs`|reexporta `html`|-|
|Auditoria com ordem fixa|-|`src/audit.rs`|`src/parity.rs`|`src/audit.rs`, `src/document.rs`|
|Superfície de agente|`src/projection.rs`|`src/agent.rs`|`src/agent.rs`|projeção `voice`|
|Selagem de extensão|`src/contract.rs`|`src/sealed.rs`|`macros-core/src/project.rs`|`src/expr.rs`, `src/length.rs`|
|Prelúdio|-|`src/prelude.rs`|`src/prelude.rs`|-|
|Cache, ETag e CSP|`src/contract.rs`, `src/policy.rs`|-|`src/cache.rs`|-|
|Formulário e CSRF|-|`src/form.rs`|`src/form.rs`|-|
|Tabela gerada de spec TOML|-|`spec/elements.toml` → `table.rs`|-|`spec/css.toml`, `spec/tailwind.toml` → `table.rs`|
|Anatomia `macros-core`|-|`html-auy-macros-core`|`template-auy-macros-core`|`css-auy-macros-core`|

Cada candidato é detalhado abaixo com o que é comum, o que continua específico e como seria provado.

## 4. Candidatos por prioridade

### P1 - forte evidência, contrato pequeno

#### 4.1 Envelope de diagnóstico

**Onde aparece:**

- `router-auy/src/error.rs`: `code`, `message`, `reproduce`, `hint`, `retryable` como forma pública.
- `template-auy/crates/template-auy-macros-core/src/diag.rs`: código fechado, mensagem, span,
  reprodução e dica.
- `html-auy/crates/html-auy-macros-core/src/diagnostic.rs`: span, mensagem, regra e ajuda.
- `css-auy/crates/css-auy-macros-core`: diagnóstico com `Span`; `css-auy/src/error.rs` propaga
  `Result` sem `panic`.

**Comum:** código de um conjunto fechado, mensagem curta, comando que reproduz, dica que não repete
valor sensível, severidade e ordenação determinística.

**Específico:** o tipo de span (`proc_macro2::Span` no macro, posição de documento no CSS, status
HTTP no router) e as variantes de erro.

**Proposta:** `commons::diag` sem dependência de proc-macro, `no_std + alloc`, com `Code`,
`Reproduce`, `Hint`, `Retryable`, `Diagnostic` e uma lista ordenada. Uma feature `diag-macro`
oferece a renderização para `compile_error!` com span. O router serializa o envelope; os macros
renderizam o mesmo conteúdo.

**Prova de aceite:** o mesmo diagnóstico tem o mesmo texto no `cargo check` e no JSON da CLI,
com golden por crate.

#### 4.2 Relatório de auditoria

**Onde aparece:**

- `html-auy/src/audit.rs`: `RULES` com ordem fixa e desempate por nó, auditoria do documento final.
- `css-auy/src/audit.rs`: dez regras, achados ordenados por posição no fonte e, na mesma posição,
  pela ordem fixa do array.
- `css-auy/src/document.rs`: relatório de documento.
- `template-auy/src/parity.rs`: modo, resultado e relatório de paridade.

**Comum:** `RuleId`, severidade, achado com regra e posição, relatório com contagem, ordem
determinística (posição, depois ordem da regra), `not_run` fora do veredito e vocabulário
`claim`/`not_proven`.

**Específico:** as regras em si, que dependem do domínio de cada crate.

**Proposta:** `commons::audit` com os tipos de relatório, a ordenação e a serialização. Cada crate
declara seu array de regras e seus achados.

**Prova de aceite:** duas execuções produzem bytes idênticos; a ordem de entrada dos achados não
muda a saída.

#### 4.3 Identidade de operação

**Onde aparece:**

- `router-auy/src/contract.rs`: `OperationId`, usado no registry, no erro e na projeção de IA.
- `router-auy/src/projection.rs`: `ToolDescriptor.operation`, derivado do registry.
- `html-auy/src/agent.rs`: `ToolId::from_operation_id`.
- `template-auy/src/interaction.rs`: `Operation`, `OperationMeta`.

**Comum:** um id canônico `module.operation`, alfabeto fechado, tamanho máximo, usado para nomear
span, tool, log e evento. Hoje cada crate revalida o próprio `&str`.

**Proposta:** `OperationId` e `ModuleName` no commons, com o alfabeto e o limite declarados uma única
vez.

**Prova de aceite:** um id aceito pelo router é aceito por html e template; a fixture inválida é
rejeitada nos três.

### P2 - forte conceito, exige reconciliação antes

#### 4.4 Vocabulário de agente

**Onde aparece:**

- `html-auy/src/agent.rs`: `ToolId`, descrição de tool, parâmetro, anúncio e região viva.
- `template-auy/src/agent.rs`: `AgentFragment`, `AgentStreamEvent`, confirmação, pedido e resultado.
- `router-auy/src/projection.rs`: `ToolDescriptor`, formulário `WebMCP`, eventos AG-UI.
- `css-auy/src/semantic.rs`: projeção `voice`.

**Comum:** o conjunto fechado de fragmentos, eventos de stream e decisão de confirmação. **Não
comum:** a renderização (html), o mapeamento para partial (template) e o registry de tools
(router).

**Proposta:** convergir somente os enums fechados e a derivação de `ToolId`, não as views.

**Risco:** a mesma palavra pode significar coisas diferentes por camada. Exige uma tabela de
equivalência antes de mover qualquer tipo.

#### 4.5 Nó semântico

**Onde aparece:**

- `html-auy/src/semantic.rs`: campos obrigatórios `id`, `name`, `nature`, `value`, `lang`, mais
  `status` e `alternative`; projeções exaustivas.
- `css-auy/src/semantic.rs`: o mesmo conjunto de 15 naturezas (incluindo `Link`, `Media` e
  `Group`); projeções `semantic`, `json`, `summary`, `cli` e `voice`.
- `template-auy` consome via prelude.
- `router-auy/src/projection.rs` projeta a superfície de IA a partir do registry.

**Comum:** um nó com significado, um conjunto fechado de naturezas e projeções derivadas do mesmo
nó, com a fronteira de redação no construtor.

**Divergência observada:** os dois conjuntos de `Nature` têm os mesmos 15 tokens, na mesma ordem.
A divergência é de tipo e de API (dois enums independentes), não de vocabulário; por isso a
convergência é para `semantic-auy`, com migração dos consumidores em seus próprios diffs.

**Implementado:** `semantic-auy` com o nó e `ProjectionKind`; cada crate migra seus projetores.

#### 4.6 Gerador de tabelas de spec

**Onde aparece:**

- `html-auy`: `spec/elements.toml` é normativo; `tools/gen_spec.py` gera `table.rs`; o teste
  `spec_parity` compara tabela e TOML; duas cópias idênticas são mantidas pelo gerador.
- `css-auy`: `spec/css.toml` e `spec/tailwind.toml`; tabela gerada com cabeçalho "Não editar" e
  `SPEC_SHA256`.

**Comum:** TOML normativo, tabela Rust derivada, cabeçalho que proíbe edição manual, hash do insumo,
teste de paridade e golden versionado.

**Proposta:** um harness de geração e paridade (dev-only), não um schema único. Cada crate mantém
seu TOML e seu gerador de domínio.

**Risco:** as duas tabelas têm formas diferentes; compartilhar o schema seria acoplamento falso.

### P3 - pequeno, decidir depois

- **Classe de cache:** `router-auy/src/contract.rs` (`CachePlan`, `Visibility`) e
  `template-auy/src/cache.rs` (`CacheClass`, `allows_304`, `VaryKey`). Comum: a classe fechada e a
  derivação de header; específico: quem aplica a política.
- **Registro de política de confiança:** `html-auy/src/third_party.rs` (`RenderPolicy` com dono,
  versão de allowlist e gatilho), `router-auy/src/authority.rs` (autorização por requisição) e a
  allowlist do CSS. Comum: a forma do registro; específico: a aplicação.
- **Harness de golden e paridade:** `template-auy/src/parity.rs`, goldens de html e css e o lint de
  manifesto do router. Dev-only, útil para os quatro.

## 5. O que não deve ir para o commons

- **Prelúdio:** `html` e `template` têm prelúdios próprios. Um prelúdio comum viraria feature soup e
  esconderia de quem depende o que cada crate garante.
- **Vocabulário de domínio:** elementos e atributos HTML, camadas e unidades CSS, métodos e status
  HTTP, `matchit` e `axum`.
- **Um logger novo:** o commons pode hospedar o módulo de telemetria, mas não é um segundo `tracing`.
- **Tipos que obrigariam o commons a depender de `html-auy`, `axum` ou `tokio`.**
- **`no_std` como tipo:** é postura de build (`html`, `template` e `css` são `no_std + alloc`;
  `router` é `std`), não contrato de dado.

## 6. Contrato: o commons é multi-módulo

**Decisão (2026-12-18):** `commons-auy` não tem um propósito único além de ser o caminho canônico
para o que é reutilizável entre as libs AUY. Ele hospeda vários módulos, e o sistema de erros é o
primeiro candidato concreto. `telemetry` deixa de ser a identidade do diretório e passa a ser um
módulo entre outros.

Consequências obrigatórias pelo modelo MAIA:

- Cada módulo tem seu próprio `MODULE.md` com `id`, `token`, `owner`, `public`, `data`, `commands`,
  `read_first` e `invariants`. Não existe módulo sem dono nem token, e `token` é único por
  `(id, token)`.
- Um diretório por módulo em `crates/`, porque `repo ctx module=X` resolve um manifesto por módulo.
  O `MODULE.md` de telemetria na raiz é herança da fase de módulo único: ele foi para
  `crates/telemetry/` antes do segundo módulo existir, para não haver dois manifestos concorrentes.
- O `README.md` e `docs/` do diretório descrevem o conjunto; contrato, invariantes e comandos
  continuam no `MODULE.md` de cada módulo.
- Dono e token são decididos por módulo. O módulo `telemetry` mantém `owner: auy-log`; os demais não
  herdam esse dono.

Layout mínimo, quando o segundo módulo existir:

```text
commons-auy/
├── Cargo.toml            # workspace; members em crates/*
├── README.md             # mapa do conjunto
├── MODULE.md             # contrato do workspace
├── docs/                 # desenho transversal
├── crates/
│   ├── telemetry/        # MODULE.md; módulo em desenho, sem crate
│   ├── diagnostic/       # crates implementados, um MODULE.md cada
│   ├── operation/
│   ├── cache/
│   ├── trust/
│   ├── parity/
│   ├── audit/
│   ├── agent/
│   ├── semantic/
│   └── spec/             # ferramenta; publish = false
└── tools/verify.sh       # gate do workspace
```

Os módulos foram abertos com dono, token e invariantes em `MODULE.md`; a telemetria continua em
desenho, sem crate.

## 7. Próximo passo verificável

1. Comparação de `SemanticNature` e `Nature`: feita; os 15 tokens coincidem.
2. Contagem de linhas duplicadas reais por crate: pendente; ainda não foi medida.
3. Dono, token e invariantes de cada módulo: registrados nos `MODULE.md` criados.
4. Migração de html, template e css para os módulos do commons: pendente, em diffs dos próprios
   crates.

O levantamento virou código; o que resta é a migração dos consumidores, que não é feita neste
repositório.
