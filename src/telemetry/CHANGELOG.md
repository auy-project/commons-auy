# Changelog — commons_auy::telemetry

Todas as mudanças notáveis do namespace `commons_auy::telemetry`, publicado em `commons-auy` desde
0.1.0; versão atual 0.1.1. Termos do usuário, na ordem da política em
`project-guidelines/docs/11-publicacao-semver.md`.

## [0.1.1] - 2026-12-19

### Adicionado

- Exemplos executáveis em `set_clock` e `now_ns`, com a semântica de relógio monotônico injetado.

## [0.1.0] - 2026-12-18

### Adicionado

- `auy_trace!` e `auy_trace_result!`: span `DEBUG` com `name = op`, pares `enter`/`exit`,
  `elapsed_ns`, `outcome` e `variant`, nos targets `auy-<módulo>` e `auy-<módulo>.internal`.
- Costura `Clock::now_ns() -> u64` com `StdClock` e `set_clock`, injetada no composition root.
- `Field`, `PolicyFields`, `RedactionPolicy`, `Projected`, `Redacted`, `PseudonymKey`, `Pseudonym`,
  `PseudonymError` e `Telemetry`: allowlist fail-closed, redação antes da projeção e correlação HMAC-SHA256.
- Testes de alvo/fases/A-B, prova de custo zero com relógio que não pode ser lido, vetores HMAC e
  prova de que valor sensível não aparece em `Debug`/`Display`.
- Testes `bottlenecks` (relógio determinístico) e `real_timing` (relógio real): ranking de
  `elapsed_ns` por operação identifica o gargalo usando somente a API do namespace.

### Mudado

- O harness de ranking usa apenas `commons_auy::telemetry`; o único crate publicado é `commons-auy`.
  Nenhum contrato depende de módulo interno publicado separadamente.

### Depreciado

### Removido

### Corrigido

### Segurança

- Nenhum subscriber global em biblioteca; nenhum argumento é capturado por `Debug`.
