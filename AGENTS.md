# AGENTS.md — commons-auy

Particularidades deste repositório. O guia do workspace (`../AGENTS.md`) continua valendo; este
arquivo só acrescenta o que é local.

- `commons-auy` é o único crate publicado. Os contratos são namespaces `commons_auy::<nome>`;
  `src/<nome>/` reúne código, prova colocalizada e documentação do módulo; os testes de integração
  ficam em `tests/`.
- Cada `src/<nome>/` guarda o dossiê de contrato (`MODULE.md`, `README.md`, `USAGE.md`,
  `CHANGELOG.md`, `llms-full.txt` e licenças). Não há crate membro por diretório e nada ali é
  publicado separadamente.
- O cliente declara somente `commons-auy = "0.1.1"`; nenhum outro nome de crate é dependência de
  consumo. Publicação por tag `v0.1.1`; o CI executa `cargo publish -p commons-auy --locked`, com o
  procedimento em `docs/ops/publicacao.md`.
- O gate é `./tools/verify.sh`; `make check` delega a ele e `make test` roda os testes com e sem
  features. `--json` devolve o envelope e `--strict` trata `not_measured` como falha.
- Derivados não são editados à mão: `clippy-report.json` e `coverage.lcov` saem de
  `make reports` e são ignorados pelo git.
- Features: `default = []`, `diag-macro` e `otlp` (exporter OTLP e `telemetry_otel::init`).
- Licença dual: `LICENSE-MIT` + `LICENSE-APACHE`.
