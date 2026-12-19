---
id: diagnostic
token: code
name: Diagnóstico e erro canônico
owner: st-all-one
context:
  token: diagnostic.code
adoption: critical
summary: Envelope único de erro com código fechado, mensagem, reprodução, dica e retentativa, ordenado de forma determinística.
roles:
  contract:
    - src/diagnostic/mod.rs
    - src/diagnostic/code.rs
    - src/diagnostic/error.rs
    - src/diagnostic/diagnostic.rs
    - src/diagnostic/message.rs
    - src/diagnostic/hint.rs
    - src/diagnostic/reproduce.rs
    - src/diagnostic/severity.rs
    - src/diagnostic/compile_error.rs
  use_case:
    - src/diagnostic/order.rs
    - src/diagnostic/text.rs
  proof:
    - src/diagnostic/code.test.rs
    - src/diagnostic/text.test.rs
    - src/diagnostic/order.test.rs
    - tests/diagnostic_contract.rs
    - tests/ui/diagnostic_diag_compile_error.rs
public:
  contracts:
    - Code
    - CodeReason
    - Diagnostic
    - DiagnosticInput
    - DiagnosticList
    - Error
    - Hint
    - Message
    - Reproduce
    - Retryability
    - Severity
    - TextReason
    - diag_compile_error!
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
read_first: [MODULE.md, src/diagnostic/mod.rs, src/diagnostic/code.rs, src/diagnostic/error.rs, src/diagnostic/order.test.rs]
invariants:
  - id: diagnostic.code_closed
    rule: "Código é tipo validado; &str arbitrário não atravessa o envelope."
    test: rejects_invalid_codes
    oracle: derived
    counterexample: "Asset.Missing"
  - id: diagnostic.single_line
    rule: "Mensagem, dica e reprodução não contêm byte de controle."
    test: rejects_control_and_empty
    oracle: derived
    counterexample: "linha\\noutra"
  - id: diagnostic.order_deterministic
    rule: "A lista é ordenada por construção; a ordem de entrada não muda a saída."
    test: push_is_permutation_invariant
    oracle: derived
    counterexample: "warning inserido antes de error"
  - id: diagnostic.retryable_timeout_only
    rule: "Retentativa é true somente em timeout."
    test: only_timeout_is_retryable
    oracle: derived
    counterexample: "Retryability::No.is_retryable() == true"
  - id: diagnostic.error_envelope
    rule: "Todo erro expõe código estável, saída de processo, reprodução e dica."
    test: error_exposes_envelope
    oracle: derived
    counterexample: "Error::code() vazio"
  - id: diagnostic.compile_error_envelope
    rule: "Com a feature diag-macro, o envelope é renderizado em compile_error! com code, message, reproduce e hint estáveis."
    test: compile_error_envelope_rendered
    oracle: derived
    counterexample: "erro de compilação sem comando de reprodução"
---

# Diagnóstico e erro canônico

> Este diretório é documentação de contrato do namespace `commons_auy::diagnostic` no crate publicado `commons-auy`; não é um crate publicável.

O envelope que toda lib AUY usa para transportar falha: `code`, `message`, `reproduce`, `hint`,
`severity` e `retryable`. Os tipos validam cada parte na construção, e `DiagnosticList` garante a
ordem canônica sem depender do chamador.

## Fronteira

- **Entra:** validação de código, mensagem, dica e reprodução; envelope imutável; lista ordenada;
  erro do próprio contrato com o modelo de erro AUY.
- **Não entra:** I/O, relógio, ambiente, serialização de framework, escrita em `stderr`, execução do
  comando de reprodução, inspeção de conteúdo sensível. O envelope transporta texto já redigido.
- **Defesa em profundidade:** a redação acontece no produtor; este módulo impede quebra de linha e
  tamanho abusivo, não vazamento semântico.

## Como mudar

- Novo campo do envelope: entra em `DiagnosticInput`, na ordem canônica documentada em
  `Diagnostic`, com validação própria e teste que recusa o valor inválido.
- Novo código de erro de um módulo consumidor: constante no módulo dono; o teste do dono garante
  que todo código declarado valida.
- Novo limite: constante pública no arquivo do tipo, nunca número solto.

## Não fazer

- Não aceitar `&str` cru em campo do envelope.
- Não ordenar na saída: a lista já sai ordenada.
- Não usar `HashMap` para achados: a ordem seria a do hasher.
- Não repetir valor sensível em mensagem, dica ou reprodução.
- Não transformar o envelope em selo de conformidade: ele prova forma, não correção de domínio.
