---
id: parity
token: report
name: Relatório de paridade
owner: st-all-one
context:
  token: parity.report
adoption: critical
summary: Distingue paridade medida de bytes, veredito de DOM do consumidor e comparação que exige pessoa, com o primeiro byte divergente localizável.
roles:
  contract:
    - src/parity/mod.rs
    - src/parity/report.rs
  proof:
    - src/parity/report.test.rs
    - tests/parity_golden.rs
public:
  contracts:
    - ParityMode
    - ParityOutcome
    - ParityReport
    - first_difference
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
read_first: [MODULE.md, src/parity/mod.rs, src/parity/report.rs, src/parity/report.test.rs]
invariants:
  - id: parity.bytes_total
    rule: "A comparação de bytes é total: igualdade de bytes implica Equal."
    test: identical_bytes_are_equal
    oracle: derived
    counterexample: "mesmos bytes com outcome Different"
  - id: parity.no_manual_green
    rule: "Manual nunca é igual; ausência de medição não vira verde."
    test: manual_is_not_equal
    oracle: derived
    counterexample: "manual().is_equal() == true"
  - id: parity.difference_in_bounds
    rule: "first_difference devolve índice dentro do menor tamanho ou o prefixo comum."
    test: first_difference_points_to_the_divergence
    oracle: derived
    counterexample: "first_difference(b\"abc\", b\"ab\") == Some(3)"
  - id: parity.golden_total
    rule: "Golden e sidecar são derivados da fixture por tools/golden.sh --bless; divergência é falha, nunca atualização automática."
    test: golden_matches_fixture
    oracle: derived
    counterexample: "sidecar com digest de outro conteúdo"
---

# Relatório de paridade

> Este diretório é documentação de contrato do namespace `commons_auy::parity` no crate publicado `commons-auy`; não é um crate publicável.

O vocabulário mínimo para migração verificável: o que foi comparado, como, com qual resultado e o
que ainda depende de uma pessoa.

## Fronteira

- **Entra:** modo, resultado, tamanhos e localização da primeira diferença.
- **Não entra:** parser de DOM, normalização, decisão de equivalência semântica, golden.
- **Defesa em profundidade:** `Manual` é um resultado de primeira classe; ele não vira `Equal`.

## Como mudar

- Novo modo: só com instrumento declarado e teste que prove o que ele mede.
- Novo resultado: atualiza `is_equal` e o relatório no mesmo diff.

## Não fazer

- Não tratar DOM como comparação automática: o parser é do consumidor.
- Não promover `Manual` a verde por timeout ou ausência de achado.
- Não guardar conteúdo comparado no relatório: só tamanhos e posição.
