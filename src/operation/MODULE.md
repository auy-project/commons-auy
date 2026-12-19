---
id: operation
token: id
name: Identidade de operação
owner: st-all-one
context:
  token: operation.id
adoption: critical
summary: Nome canônico module.operation que uma operação tem em span, log, tool e evento, validado uma única vez.
roles:
  contract:
    - src/operation/mod.rs
    - src/operation/id.rs
    - src/operation/error.rs
  proof:
    - src/operation/id.test.rs
public:
  contracts:
    - Error
    - IdReason
    - ModuleName
    - OperationId
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
read_first: [MODULE.md, src/operation/mod.rs, src/operation/id.rs, src/operation/error.rs, src/operation/id.test.rs]
invariants:
  - id: operation.id_qualified
    rule: "Todo OperationId aceito tem ao menos dois segmentos válidos: módulo e operação."
    test: accepted_ids_are_qualified
    oracle: derived
    counterexample: "search"
  - id: operation.single_spelling
    rule: "as_str, module e operation derivam do mesmo texto validado."
    test: splits_module_and_operation
    oracle: derived
    counterexample: "router.search com módulo vazio"
  - id: operation.module_closed
    rule: "Módulo é um segmento minúsculo; nome fora do alfabeto é recusado."
    test: rejects_invalid_module_names
    oracle: derived
    counterexample: "Router"
  - id: operation.error_envelope
    rule: "Todo erro expõe código estável, saída de processo, reprodução e dica."
    test: error_exposes_envelope
    oracle: derived
    counterexample: "Error::code() vazio"
---

# Identidade de operação

> Este diretório é documentação de contrato do namespace `commons_auy::operation` no crate publicado `commons-auy`; não é um crate publicável.

O nome `module.operation` é a chave que atravessa span, log estruturado, tool de agente e evento.
Este módulo é o único lugar que valida esse texto: os demais derivam dele ou comparam com ele.

## Fronteira

- **Entra:** validação de módulo e de id; separação do prefixo; texto canônico.
- **Não entra:** registro de operações, autorização, rota, handler, unicidade global. O registry de
  cada crate é quem garante que dois ids não colidem.
- **Defesa em profundidade:** o id é dado; quem o recebe de fora valida com este tipo antes de usá-lo
  como nome de span ou tool.

## Como mudar

- Novo alfabeto: muda `validate_segment`, o limite e os testes ao mesmo tempo.
- Nova parte do id: o texto canônico continua um só; nada de campo derivado divergente.

## Não fazer

- Não aceitar `&str` cru em `span!`, `toolname` ou nome de evento.
- Não construir o id por concatenação sem validar o resultado.
- Não comparar ids por prefixo de string: compare o tipo.
