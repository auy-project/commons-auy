# Changelog

Todas as mudanças notáveis deste workspace. Termos do usuário (o que mudou para quem usa), na
ordem SemVer; a política está em `project-guidelines/docs/11-publicacao-semver.md` e
`CHANGELOG.md` é obrigatório em todo crate publicado.

## [0.1.0] - 2026-12-18

### Adicionado
- Crate `telemetry-auy` com `auy_trace!`/`auy_trace_result!`, costura `Clock` e prova de custo zero.
- Instrumentação das operações e regras de todos os crates do workspace; testes de ranking
  determinístico e de medição com relógio real identificam o maior `elapsed_ns` por operação.
- `USAGE.md` e `llms-full.txt` em cada crate; `docs/usage/README.md` com o resumo geral e o estado da proposta; `llms.txt` e `llms-full.txt` na raiz.
- Workspace `commons-auy` com os módulos transversais `diagnostic`, `operation`, `cache`,
  `trust`, `parity`, `audit`, `agent`, `semantic` e `spec`, cada um com o seu `MODULE.md`.
- `telemetry-auy`: allowlist `Field`/`PolicyFields`, `RedactionPolicy`, `Redacted`, `PseudonymKey`,
  `Pseudonym` (HMAC-SHA256) e `Telemetry`.
- `telemetry-otel-auy`: crate de adaptação com feature `otlp`, `Config`, `Endpoint`, `Sampler`,
  `Guard`, exporter gRPC via Collector e shutdown com timeout.
- `diagnostic-auy`: feature `diag-macro` com `diag_compile_error!`, provada por `trybuild`.
- `parity-auy`: harness de golden dev-only (`tools/golden.sh`), com golden e sidecar derivados.

### Mudado
- `CacheClass::cache_control` e `allows_revalidation` deixaram de ser `const fn` para aceitar a instrumentação por função.
### Depreciado

### Removido

### Corrigido

### Segurança
