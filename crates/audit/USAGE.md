# commons_auy::audit — guia de uso

Relatório de auditoria com achados ordenados de forma determinística: posição no fonte primeiro,
depois a ordem declarada das regras pelo dono. Use quando html/css/template precisam produzir o
mesmo conjunto de achados na mesma ordem.

## Quando usar

- Para reunir achados de um conjunto fechado de regras.
- Para garantir que a ordem de inserção não altere a saída.
- Para expor regras desconhecidas sem descartá-las.

Não use para definir as regras, analisar a fonte ou julgar gravidade de domínio.

## Instalação

```toml
[dependencies]
commons-auy = "0.1.0"
```

## Caminho correto

```rust
use commons_auy::audit::{Finding, Report, RuleId, Severity};

let first = RuleId::try_new("no_empty")?;
let second = RuleId::try_new("lang_missing")?;
let mut report = Report::new();
report.push(Finding::new(second, 8, Severity::Warning));
report.push(Finding::new(first, 0, Severity::Error));

let order = [first, second];
let ordered = report.ordered(&order);
assert_eq!(ordered[0].rule(), first);
```

Regra fora de `order` vem depois das declaradas na mesma posição, visível. `RuleId` aceita apenas
`[a-z][a-z0-9_]*`.

## Integração

- O dono das regras declara `order` e seus testes; `commons_auy::audit` só ordena.
- `commons_auy::diagnostic` transporta cada achado para fora do crate.
- `commons_auy::telemetry` instrumenta `push`, `ordered` e `rank` em `auy-audit`.

## Invariantes verificadas

`audit.rule_closed` · `audit.order_deterministic` · `audit.unknown_rule_last` ·
`audit.error_envelope`.

## Não fazer

- Não guardar a ordem em `HashMap`.
- Não descartar achado de regra desconhecida.
- Não comparar posições de arquivos diferentes.

## Verificação

```sh
cargo test -p commons-auy
cargo clippy -p commons-auy --all-targets -- -D warnings
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
