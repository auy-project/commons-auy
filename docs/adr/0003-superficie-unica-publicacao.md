# 0003 — Superfície única de publicação

**Status:** aceita e aplicada ao projeto `auy:commons-auy`.

## Gatilho

O layout anterior tratava cada contrato como um crate publicável: dez folhas publicáveis mais
`spec-auy` como ferramenta interna, com publicação folha → raiz e espera pelo índice entre uploads.
Isso expunha ao consumidor uma lista de nomes, exigia versionamento coordenado de onze manifests e
fazia a comprovação de dependência no `cargo package` depender de um crate já publicado. O diff para
`0.1.0` passa a ter um único `.crate` e uma única versão.

## Pedido

Publicar um produto só, `commons-auy`, com os contratos reorganizados como namespaces
`commons_auy::<nome>`. O cliente declara apenas `commons-auy = "0.1.0"`. Os diretórios `crates/<nome>/`
permanecem como documentação de contrato (`MODULE.md`, `README.md`, `USAGE.md`, `CHANGELOG.md`,
`llms-full.txt` e licenças); o código vai para `src/<nome>/` e os testes de integração para `tests/`.

## População afetada

Consumidores das libs AUY, mantenedores dos contratos e operadores da publicação. Para quem usa, a
mudança é um nome de dependência a menos; para quem mantém, um manifesto e uma ordem de upload a
menos. Nenhum contrato muda de nome ou de invariante — muda o caminho pelo qual é alcançado.

## Oráculo

Derivado: a exigência de uma identidade crates.io estável por produto
(`project-guidelines/docs/11-publicacao-semver.md`), a política de gates sem duplicação (ADR 0001)
e a fronteira de telemetria (ADR 0002). A razão de ser dos contratos é facilitar o consumidor; uma
superfície de publicação que obriga o consumidor a conhecer a topologia interna contraria isso.

## Contraexemplo

Um `README.md` que instrui `spec-auy` por dependência de caminho, um `Cargo.toml` de consumidor com
onze linhas de dependência, ou um `cargo package` que só passa depois de publicar uma folha. Todos
devem falhar em revisão: o produto é um, não um grafo de módulos publicáveis.

## Alternativas reais

1. Publicar os onze crates na ordem folha → raiz. Rejeitada: expõe a topologia interna, multiplica
   versões e docs.rs, exige espera pelo índice e mantém `pkg.check` condicionado a publicação
   prévia. É o custo que o diff remove.
2. Manter crates internos por dependência de caminho sem versão e só publicar um agregado.
   Rejeitada: dependência de caminho não é utilizável por consumidor externo, não tem identidade
   no registro e não resolve a pergunta "qual versão eu instalo?".
3. Publicar um único crate achatando os contratos na raiz, sem namespaces. Rejeitada: colide nomes
   repetidos (`Error`, `Field`, `Severity`, `TextReason`) e perde a fronteira de cada contrato.

## Escolha

`commons-auy` `0.1.0` é o único crate publicado, com `default = []`, `diag-macro` e `otlp`. As
macros `auy_trace!` e `auy_trace_result!` ficam na raiz; `diag_compile_error!` depende de
`diag-macro` e `telemetry_otel::init` depende de `otlp`. Os itens listados no `public.contracts` de
cada `crates/<nome>/MODULE.md` continuam com os mesmos nomes, agora sob `commons_auy::<nome>`.
O único comando de publicação é `cargo publish -p commons-auy --locked`.

## Consequência

- O consumidor passa a ter uma dependência e um ponto de atualização; nenhum outro nome de crate é
  apresentado como dependência na documentação ativa.
- Não existe ordem de publicação, espera de índice nem crate `publish = false` no grafo interno:
  `spec`, antes ferramenta isolada, é namespace como os demais.
- O empacotamento deixa de depender de uma publicação anterior; `api.semver` começa em `0.1.0`,
  sem baseline, e passa a comparar a partir do próximo release.
- Os diretórios `crates/<nome>/` sobrevivem só como documentação; o `MODULE.md` raiz passa a ser a
  autoridade da superfície pública.
- Os ADRs 0001 e 0002 permanecem como registro histórico do desenho anterior; não são reescritos.

## Não provado

Que a migração dos consumidores (`html`, `template`, `css`, `router`) esteja concluída nos
repositórios deles; que docs.rs já tenha indexado a primeira publicação no momento da revisão; que
a mudança de caminho não exija ajuste em código de terceiros que use os nomes antigos.

## Gatilho de reavaliação

Necessidade real de versionar um contrato em ritmo diferente do crate, conflito de nomes que exija
separação de namespaces, ou exigência de consumidor que só aceite publicação independente.

## Atualização — co-localização MAIA (2026-12-19)

O corpo desta ADR permanece como registro da decisão de publicação. O layout da documentação foi
refinado: os dossiês antes em `crates/<nome>/` passaram a viver em `src/<nome>/`, junto ao código
e à prova colocalizada. O módulo é a unidade de contexto, trabalho e verificação; nenhum `Cargo.toml`
foi criado e o comando de publicação continua `cargo publish -p commons-auy --locked`.
