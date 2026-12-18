# AGENTS.md — commons-auy

Particularidades deste repositório. O guia do workspace (`../AGENTS.md`) continua valendo; este
arquivo só acrescenta o que é local.

- Workspace Cargo com vários módulos transversais, um diretório por módulo em `crates/`
  (`diagnostic/`, `operation/`, `cache/`, `trust/`, `parity/`, `audit/`, `agent/`, `semantic/`,
  `spec/`), cada um com o seu `MODULE.md`. O contrato da raiz é `MODULE.md`.
- O gate é `./tools/verify.sh`; `make check` delega a ele. Ele cobre fmt, clippy (duas features),
  testes (duas features), deny, machete, rustdoc, typos, identidade de manifesto, tamanho e
  empacotamento. `--json` devolve o envelope e `--strict` trata `not_measured` como falha.
- `crates/telemetry/` tem contrato (`MODULE.md`) mas ainda não é crate membro do workspace.
- Derivados não são editados à mão: `clippy-report.json` e `coverage.lcov` saem de
  `make reports` e são ignorados pelo git.
- `spec-auy` é interno (`publish = false`); os demais crates são publicáveis.
- Licença dual: `LICENSE-MIT` + `LICENSE-APACHE`.
