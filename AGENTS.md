# AGENTS.md — commons-auy

Particularidades deste repositório. O guia do workspace (`../AGENTS.md`) continua valendo; este
arquivo só acrescenta o que é local.

- `commons-auy` é o único crate publicado. Os contratos são namespaces `commons_auy::<nome>`;
  `src/<nome>/` contém o código e os testes de integração ficam em `tests/`.
- `crates/<nome>/` guarda apenas documentação de contrato (`MODULE.md`, `README.md`, `USAGE.md`,
  `CHANGELOG.md`, `llms-full.txt` e licenças). Não há crate membro por diretório e nada ali é
  publicado.
- O cliente declara somente `commons-auy = "0.1.0"`; nenhum outro nome de crate é dependência de
  consumo. Publicação: `cargo publish -p commons-auy --locked`, com o procedimento em
  `docs/ops/publicacao.md`.
- O gate é `./tools/verify.sh`; `make check` delega a ele e `make test` roda os testes com e sem
  features. `--json` devolve o envelope e `--strict` trata `not_measured` como falha.
- Derivados não são editados à mão: `clippy-report.json` e `coverage.lcov` saem de
  `make reports` e são ignorados pelo git.
- Features: `default = []`, `diag-macro` e `otlp` (exporter OTLP e `telemetry_otel::init`).
- Licença dual: `LICENSE-MIT` + `LICENSE-APACHE`.
