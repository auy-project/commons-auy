# Changelog — commons_auy::diagnostic

Política SemVer 2.0: `project-guidelines/docs/11-publicacao-semver.md`. Namespace publicado em `commons-auy` desde 0.1.0; versão atual 0.1.1, o único crate publicado.

## [0.1.1] - 2026-12-19

### Adicionado

- Exemplos executáveis em `Code::try_new`, `Diagnostic::from_input`, `DiagnosticList::push` e `iter`.

## [0.1.0] - 2026-12-18

### Adicionado

- Superfície inicial: `Code`, `Message`, `Reproduce`, `Hint`, `Severity`, `Retryability`,
  `Diagnostic`, `DiagnosticInput` e `DiagnosticList`, com tipos de erro estruturado.
- Feature `diag-macro`: `diag_compile_error!` renderiza o envelope em `compile_error!`, provado por teste de compilação.

### Mudado

### Depreciado

### Removido

### Corrigido

### Segurança
