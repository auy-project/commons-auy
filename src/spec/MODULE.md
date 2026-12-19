---
id: spec
token: table
name: Contrato de tabela gerada
owner: st-all-one
context:
  token: spec.table
adoption: critical
summary: Cabeçalho canônico e hash do insumo para tabelas derivadas de TOML normativo, sem conhecer o schema do dono.
roles:
  contract:
    - src/spec/mod.rs
    - src/spec/table.rs
    - src/spec/error.rs
  proof:
    - src/spec/table.test.rs
public:
  contracts:
    - Error
    - GeneratedTable
    - GENERATED_MARKER
    - digest
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
read_first: [MODULE.md, src/spec/mod.rs, src/spec/table.rs, src/spec/error.rs, src/spec/table.test.rs]
invariants:
  - id: spec.digest_pinned
    rule: "O hash do insumo é SHA-256 e o hexadecimal é minúsculo."
    test: digest_matches_known_vector
    oracle: derived
    counterexample: "vetor conhecido de abc divergindo"
  - id: spec.header_stable
    rule: "O cabeçalho é determinístico, sem timestamp nem caminho absoluto."
    test: header_is_stable
    oracle: derived
    counterexample: "cabeçalho com data de geração"
  - id: spec.stale_rejected
    rule: "Insumo que não corresponde ao hash declarado é recusado."
    test: verify_rejects_stale_spec
    oracle: derived
    counterexample: "spec editada sem regerar a tabela"
---

# Contrato de tabela gerada

> Este diretório é documentação de contrato do namespace `commons_auy::spec` no crate publicado `commons-auy`; não é um crate publicável.

O elo comum entre as tabelas derivadas de `spec/*.toml` em html e css: o arquivo gerado se
identifica por um cabeçalho estável e o insumo é pinado por SHA-256. O schema continua no
crate dono; este módulo só decide o que "tabela em dia" significa.

## Fronteira

- **Entra:** hash do insumo, cabeçalho, comparação e erro.
- **Não entra:** parsing de TOML, geração da tabela, schema, golden do crate dono.
- **Defesa em profundidade:** arquivo derivado começa pelo marcador `@generated`, então o
  gate de tamanho e o revisor sabem que ele não é editado à mão.

## Como mudar

- Novo formato de cabeçalho: muda aqui e no gerador de cada crate no mesmo diff.
- Novo algoritmo: só com ADR e migração dos hashes declarados.

## Não fazer

- Não incluir timestamp, caminho absoluto ou host no cabeçalho.
- Não aceitar tabela sem cabeçalho por conveniência.
- Não tratar hash em dia como prova de correção da tabela.
