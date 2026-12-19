# commons_auy::parity — guia de uso

Vocabulário de paridade: o que foi comparado, como, com qual resultado e o que ainda depende de
pessoa. Use em migrações verificáveis e goldens.

## Quando usar

- Para comparar bytes de saída esperada e obtida (`ParityReport::compare_bytes`).
- Para registrar um veredito de DOM feito pelo consumidor (`compare_dom`).
- Para declarar explicitamente que a comparação exige humano (`manual`).
- Para localizar o primeiro byte divergente (`first_difference`).

Não use como parser de DOM, normalizador nem decidente de equivalência semântica.

## Instalação

```toml
[dependencies]
commons-auy = "0.1.1"
```

Para golden dev-only, use `tools/golden.sh`: a divergência é falha; `tools/golden.sh --bless`
regenera golden e sidecar a partir da fixture versionada. Nenhum desses arquivos é editado à mão.

## Caminho correto

```rust
use commons_auy::parity::{first_difference, ParityReport};

assert_eq!(first_difference(b"abc", b"abd"), Some(2));
assert_eq!(first_difference(b"abc", b"ab"), Some(2));

let equal = ParityReport::compare_bytes(b"abc", b"abc");
assert!(equal.is_equal());

let manual = ParityReport::manual();
assert!(!manual.is_equal());
```

`Manual` é resultado de primeira classe: ausência de medição nunca vira verde. O relatório guarda
somente modo, resultado e tamanhos; nunca o conteúdo comparado.

## Integração

- `commons_auy::spec` prova frescor da tabela; `commons_auy::parity` prova igualdade da saída derivada.
- `commons_auy::diagnostic` transporta a falha quando a paridade diverge.
- `commons_auy::telemetry` instrumenta `compare_bytes` e `first_difference` em `auy-parity`.

## Invariantes verificadas

`parity.bytes_total` · `parity.no_manual_green` · `parity.difference_in_bounds`.

## Não fazer

- Não tratar DOM como comparação automática.
- Não promover `Manual` a verde por timeout ou ausência de achado.
- Não guardar conteúdo comparado no relatório.

## Verificação

```sh
cargo test -p commons-auy
cargo clippy -p commons-auy --all-targets -- -D warnings
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
