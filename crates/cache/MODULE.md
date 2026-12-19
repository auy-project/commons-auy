---
id: cache
token: class
name: Classe de cache
owner: st-all-one
context:
  token: cache.class
adoption: critical
summary: Conjunto fechado de cacheabilidade com derivação única de Cache-Control e elegibilidade a revalidação.
roles:
  contract:
    - src/cache/mod.rs
    - src/cache/class.rs
  proof:
    - src/cache/class.test.rs
public:
  contracts:
    - CacheClass
  events: []
data:
  tables: []
  migrations: []
commands:
  test: cargo test -p commons-auy
  verify: ./tools/verify.sh
read_first: [MODULE.md, src/cache/mod.rs, src/cache/class.rs, src/cache/class.test.rs]
invariants:
  - id: cache.no_store_never_revalidates
    rule: "NoStore não é revalidável com 304."
    test: no_store_never_revalidates
    oracle: derived
    counterexample: "NoStore.allows_revalidation() == true"
  - id: cache.not_immutable_by_default
    rule: "Public e Private não emitem max-age nem immutable."
    test: public_is_not_immutable
    oracle: derived
    counterexample: "public, max-age=31536000"
  - id: cache.header_total
    rule: "Toda classe declara header não vazio."
    test: every_class_has_header
    oracle: derived
    counterexample: "variante nova sem braço no match"
---

# Classe de cache

> Este diretório é documentação de contrato do namespace `commons_auy::cache` no crate publicado `commons-auy`; não é um crate publicável.

O vocabulário mínimo de cacheabilidade que router e template compartilham. O adaptador aplica o
header; este módulo decide qual header uma classe produz.

## Fronteira

- **Entra:** conjunto fechado, header derivado, elegibilidade a revalidação.
- **Não entra:** `ETag`, `Vary`, condicional, origem, cookie, autorização. Isso é política do
  router ou metadado da view.
- **Defesa em profundidade:** `NoStore` é o padrão seguro; quem quer cache declara a classe.

## Como mudar

- Nova classe: atualiza `ALL`, `cache_control`, `allows_revalidation`, `Display` e o teste de
  totalidade no mesmo diff.
- Nova regra de header: é decisão de política, com ADR no crate que a aplica.

## Não fazer

- Não aceitar string de header do chamador.
- Não usar `max-age` para resposta sem validador.
- Não representar classe como booleano de cacheável/não cacheável: a distinção é a revalidação.
