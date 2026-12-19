# commons_auy::cache — guia de uso

Classe de cacheabilidade com derivação única de `Cache-Control` e elegibilidade a revalidação. Use
quando router/template precisam decidir **qual header** uma classe produz, sem aceitar string do
chamador.

## Quando usar

- Para traduzir uma decisão de domínio (`Public`, `Private`, `NoStore`) em header canônico.
- Para saber se `304` é admitido com validador.
- Para enumerar classes em relatórios e golden (`CacheClass::ALL`).

Não use para ETag, `Vary`, requisições condicionais, cookie ou autorização: header e política são do
adaptador.

## Instalação

```toml
[dependencies]
commons-auy = "0.1.1"
```

## Caminho correto

```rust
use commons_auy::cache::CacheClass;

assert_eq!(CacheClass::Public.cache_control(), "public, no-cache");
assert_eq!(CacheClass::Private.cache_control(), "private, no-cache");
assert_eq!(CacheClass::NoStore.cache_control(), "no-store");
assert!(CacheClass::Public.allows_revalidation());
assert!(!CacheClass::NoStore.allows_revalidation());
```

`Public` e `Private` permitem guardar, mas exigem revalidação: nunca `max-age` nem `immutable` por
padrão. `NoStore` é o padrão seguro e nunca revalida.

> `cache_control` e `allows_revalidation` são funções instrumentadas e, por isso, não são
> `const fn` (mudança registrada no CHANGELOG).

## Integração

- `commons_auy::operation` nomeia a operação que aplica a classe.
- `commons_auy::telemetry` instrumenta as duas derivações com spans `DEBUG` em `auy-cache`.
- O adaptador (router/template) é quem escreve o header na resposta.

## Invariantes verificadas

`cache.no_store_never_revalidates` · `cache.not_immutable_by_default` · `cache.header_total`.

## Não fazer

- Não aceitar string de header do chamador.
- Não usar `max-age` sem validador.
- Não representar classe como booleano: a distinção útil é a revalidação.

## Verificação

```sh
cargo test -p commons-auy
cargo clippy -p commons-auy --all-targets -- -D warnings
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
