# Changelog

Todas as mudanças notáveis do crate publicado `commons-auy`, em termos do usuário (o que mudou para
quem usa), na ordem SemVer. A política está em `project-guidelines/docs/11-publicacao-semver.md`.

## [0.1.1] - 2026-12-19

### Adicionado

- Exemplos executáveis na documentação de funções públicas (código, operação, diagnóstico, cache,
  auditoria, paridade, política e relógio de telemetria), publicados no docs.rs.
- `html_root_url` apontando para a documentação desta versão.

### Mudado

- Os dossiês de contrato passam a viver em `src/<nome>/`, ao lado do código e da prova colocalizada.
- Toda a documentação de instalação e links do docs.rs passa a referir `0.1.1`; `0.1.0` permanece
  publicado e imutável.

### Segurança

- Nenhuma mudança de API, validação ou comportamento de runtime.

## [0.1.0] - 2026-12-18

Primeira publicação no crates.io: um único crate, `commons-auy`, com todos os contratos acessíveis
por namespace. Não há versão anterior e, portanto, nenhum baseline semver.

### Adicionado

- `auy_trace!`/`auy_trace_result!`, costura `Clock` e prova de custo zero no namespace `telemetry`.
- Allowlist `Field`/`PolicyFields`, `RedactionPolicy`, `Redacted`, `PseudonymKey`, `Pseudonym`
  (HMAC-SHA256) e `Telemetry`.
- Namespace `telemetry_otel` com feature `otlp`, `Config`, `Endpoint`, `Sampler`, `Guard`, exporter
  gRPC via Collector e shutdown com timeout.
- `diag_compile_error!` no namespace `diagnostic`, atrás da feature `diag-macro`, provado por
  `trybuild`.
- Harness de golden dev-only no namespace `parity`, com golden e sidecar derivados.
- `USAGE.md` e `llms-full.txt` por namespace, resumo em `docs/usage/README.md`, índice em
  `llms.txt` e contexto em `llms-full.txt`.

### Mudado

- Superfície única: os contratos antes separados em crates passam a viver nos namespaces
  `commons_auy::<nome>`. O consumidor declara apenas `commons-auy = "0.1.0"`; nenhum crate interno
  é publicado e nenhuma dependência de caminho é exposta. Decisão em
  `docs/adr/0003-superficie-unica-publicacao.md`.
- Instrumentação das operações e regras de todos os namespaces; testes de ranking determinístico e
  de medição com relógio real identificam o maior `elapsed_ns` por operação.
- `CacheClass::cache_control` e `allows_revalidation` deixaram de ser `const fn` para aceitar a
  instrumentação por função.

### Depreciado

### Removido

### Corrigido

### Segurança
