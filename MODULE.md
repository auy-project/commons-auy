---
id: commons
token: workspace
name: Commons AUY
owner: st-all-one
context:
  token: commons.workspace
adoption: critical
summary: Workspace dos módulos transversais AUY (erro, operação, cache, confiança, paridade, auditoria, agente, semântica e spec) sob um único gate.
public:
  contracts: []
  events: []
data:
  tables: []
  migrations: []
commands:
  test: make test
  verify: ./tools/verify.sh
read_first: [MODULE.md, README.md, Cargo.toml, tools/verify.sh, .github/workflows/ci.yml, docs/design/00-plano-aioa.md]
invariants: []
---

# Commons AUY

> **Estado:** versão `0.1.0` fechada na revisão final; publicação pendente. Camada: C3 (`adoption: critical`).
> O sinal do módulo é `./tools/verify.sh` (`--json` devolve o envelope; `--strict` trata
> `not_measured` como falha). O que não foi medido é listado, nunca contado como verde.
> CI: `.github/workflows/ci.yml`; publicação local em `docs/ops/publicacao.md`, sem depender de CI.

## A frase de forma

Contratos puros entram como crates membros → um gate único verifica cada módulo → saem crates
publicáveis, cada um com o seu `MODULE.md`.

## Fronteira

|Responsabilidade|Dono|Não faz|
|---|---|---|
|Contrato do workspace e gate único|este `MODULE.md`|Não implementa regra de módulo membro|
|Política de telemetria e redação|`crates/telemetry/MODULE.md`|Não instala subscriber em biblioteca|

As invariantes deste workspace são as dos módulos membros: cada `MODULE.md` é dono das suas.

## Como mudar

- Novo módulo: diretório em `crates/` com `MODULE.md`, `Cargo.toml` com `[lints] workspace = true`, `include` com licenças e `CHANGELOG.md`, entrada em `members` e na lista de publicação do CI.
- Novo gate: preencher sinal, linha de base, erro acionável, população, ADR e teste de remoção;
  declarar `not_measured` quando não roda.
- Mudança de lint: altera `[workspace.lints]` na raiz (canônico em
  `project-guidelines/templates/lints.toml`), nunca em um membro.

## Gates

`./tools/verify.sh` executa, nesta ordem: `fmt.check`, `lint.clippy` (duas features), `test.unit`,
`test.no_default`, `obs.instrument` (`cargo test -p telemetry-auy`, incluindo os testes de ranking
determinístico e de relógio real), `obs.instrument.coverage` (`tools/check_instrumentation.sh`),
`deps.policy`, `deps.unused`, `doc.build`, `doc.typos`, `manifest.identity` e `size.file_length`.

Os demais gates do catálogo (`doc.links`, `feature.matrix`, `api.snapshot`, `api.semver`,
`pkg.check`, `pkg.dry_run`, `proof.*`, `quality.sonar.*`, mutação e fuzz) são declarados como
`not_measured` ou condicionais; nenhum é verde sem execução. `pkg.check` depende da publicação de
`telemetry-auy`: o `cargo package` resolve a dependência no índice, não pelo caminho local; a ordem
é `telemetry-auy` → consumidores. O Verus é opt-in (`project-guidelines/docs/12` §2).
`obs.instrument.coverage.per_function` (acessores e `const fn` fora da regra de decisão) permanece
`not_measured`; os demais `obs.instrument.*` são provados pelos testes de `telemetry-auy`.

## Não fazer

- Não editar derivado (`clippy-report.json`, `coverage.lcov`, `target/`).
- Não criar segundo gate: `./tools/verify.sh` é o caminho único.
- Não aceitar `unwrap`, `expect`, `panic`, indexação ou cast no código de biblioteca.
- Não transformar `not_measured` em verde.
