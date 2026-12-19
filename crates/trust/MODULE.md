---
id: trust
token: policy
name: Registro de política de confiança
owner: st-all-one
context:
  token: trust.policy
adoption: critical
summary: Declaração mínima de uma allowlist com dono, versão e gatilho de reavaliação, como dado validado e não como autoridade.
roles:
  contract:
    - src/trust/mod.rs
    - src/trust/policy.rs
    - src/trust/error.rs
  proof:
    - src/trust/policy.test.rs
public:
  contracts:
    - Error
    - Owner
    - PolicyRecord
    - TextReason
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
read_first: [MODULE.md, src/trust/mod.rs, src/trust/policy.rs, src/trust/error.rs, src/trust/policy.test.rs]
invariants:
  - id: trust.owner_required
    rule: "Política sem dono não existe; dono vazio é recusado."
    test: rejects_empty_owner
    oracle: derived
    counterexample: "PolicyRecord::try_new(\"\", \"v1\", \"gatilho\")"
  - id: trust.trigger_required
    rule: "Gatilho de reavaliação é texto de uma linha; multilinha é recusado."
    test: rejects_multiline_trigger
    oracle: derived
    counterexample: "linha\\noutra"
  - id: trust.error_envelope
    rule: "Todo erro expõe código estável, saída de processo, reprodução e dica."
    test: error_exposes_envelope
    oracle: derived
    counterexample: "Error::code() vazio"
---

# Registro de política de confiança

> Este diretório é documentação de contrato do namespace `commons_auy::trust` no crate publicado `commons-auy`; não é um crate publicável.

Qualquer allowlist (renderer de terceiro, auditoria de CSS, conteúdo de usuário) precisa declarar
quem responde por ela, qual versão está valendo e o que força reavaliação. O módulo dá forma a essa
declaração; não decide o conteúdo.

## Fronteira

- **Entra:** dono, versão, gatilho, todos validados como texto curto de uma linha.
- **Não entra:** a lista permitida, a comparação com o conteúdo real, a autorização. Isso fica no
  módulo que usa a política.
- **Defesa em profundidade:** política incompleta não é construída, então um renderer não entra no
  registry sem dono e gatilho.

## Como mudar

- Novo campo obrigatório: entra no `try_new`, no `MODULE.md` e no teste que recusa o valor inválido.
- Nova validação de conteúdo: é regra do módulo consumidor, não deste registro.

## Não fazer

- Não aceitar política ausente como permissão.
- Não repetir valor sensível no dono ou no gatilho.
- Não tratar registro preenchido como selo de segurança.
