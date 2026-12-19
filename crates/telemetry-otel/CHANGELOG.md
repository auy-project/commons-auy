# Changelog — commons_auy::telemetry_otel

Política SemVer 2.0: `project-guidelines/docs/11-publicacao-semver.md`. Namespace publicado em `commons-auy` 0.1.0, o único crate publicado; conteúdo imutável após o release.

## [0.1.0] - 2026-12-18

- Feature `otlp` com `init`, `Guard`, `Config`, `Endpoint`, `Sampler` e `Error`: exporter gRPC via Collector, sampler head, resource allowlist e shutdown com timeout.

### Mudado

### Depreciado

### Removido

### Corrigido

### Segurança
- Headers de autenticação não são copiados para `Config`, `Debug`, dica ou erro; o exporter lê do ambiente do root.
