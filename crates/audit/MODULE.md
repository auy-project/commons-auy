---
id: audit
token: finding
name: Relatório de auditoria
owner: st-all-one
context:
  token: audit.finding
adoption: critical
summary: Achados com regra nomeada e posição no fonte, reunidos num relatório cuja ordem é determinística e declarada pelo dono das regras.
roles:
  contract:
    - src/audit/mod.rs
    - src/audit/rule.rs
    - src/audit/report.rs
    - src/audit/error.rs
  proof:
    - src/audit/rule.test.rs
    - src/audit/report.test.rs
public:
  contracts:
    - Error
    - Finding
    - Report
    - RuleId
    - Severity
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
read_first: [MODULE.md, src/audit/mod.rs, src/audit/report.rs, src/audit/rule.rs, src/audit/report.test.rs]
invariants:
  - id: audit.rule_closed
    rule: "Regra é nome validado; nome fora do alfabeto não entra no relatório."
    test: rejects_invalid_rules
    oracle: derived
    counterexample: "Main"
  - id: audit.order_deterministic
    rule: "A ordem de saída não depende da ordem de inserção."
    test: ordered_is_permutation_invariant
    oracle: derived
    counterexample: "mesmos achados inseridos ao contrário"
  - id: audit.unknown_rule_last
    rule: "Regra fora da ordem declarada vem depois das conhecidas na mesma posição."
    test: unknown_rule_comes_last
    oracle: derived
    counterexample: "z_unknown antes de a_one em offset igual"
  - id: audit.error_envelope
    rule: "Todo erro expõe código estável, saída de processo, reprodução e dica."
    test: error_exposes_envelope
    oracle: derived
    counterexample: "Error::code() vazio"
---

# Relatório de auditoria

> Este diretório é documentação de contrato do namespace `commons_auy::audit` no crate publicado `commons-auy`; não é um crate publicável.

O formato de achado que html, css e template reimplementam: uma regra com nome, uma posição e uma
gravidade, ordenados por posição e depois pela ordem declarada das regras.

## Fronteira

- **Entra:** nome de regra validado, achado, relatório e ordenação determinística.
- **Não entra:** as regras, a análise que as produz, a fonte auditada, a gravidade de domínio.
  Cada crate dono declara seu array de regras e seus testes.
- **Defesa em profundidade:** regra desconhecida nunca some nem se mistura às conhecidas; ela fica
  no fim, visível.

## Como mudar

- Nova regra no crate dono: entra no array de ordem e num teste que a exercita.
- Nova forma de achado: atualiza `Finding`, `ordered` e o golden de ordem no mesmo diff.

## Não fazer

- Não guardar a ordem num `HashMap`: a saída perderia determinismo.
- Não descartar achado de regra desconhecida.
- Não usar a posição de um arquivo para comparar com a de outro.
