# Changelog — commons_auy::cache

Política SemVer 2.0: `project-guidelines/docs/11-publicacao-semver.md`. Namespace publicado em `commons-auy` 0.1.0, o único crate publicado; conteúdo imutável após o release.

## [0.1.0] - 2026-12-18

### Adicionado

- Superfície inicial: `CacheClass` com `cache_control` e `allows_revalidation` derivados.

### Mudado

- `cache_control` e `allows_revalidation` são agora funções instrumentadas, não `const fn`.

### Depreciado

### Removido

### Corrigido

### Segurança
