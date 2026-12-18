# 0001 - Quality gate do Sonar sem condição de duplicação

**Status:** aceita e aplicada ao projeto `auy:commons-auy`.

## Gatilho

A primeira análise com o analisador Rust ativo reprovou o quality gate por
`new_duplicated_lines_density` 4,58% (limite 3%). A duplicação medida está concentrada nos
envelopes de erro de cada módulo: `crates/trust/src/error.rs` 66,7%, `crates/audit/src/error.rs` 49,2%,
`crates/agent/src/error.rs` 37,3%, `crates/diagnostic/src/error.rs` 21,5%.

## Pedido

Desconsiderar esse erro como bloqueio, porque o modelo MAIA exige um `Error` público por módulo
(um dono, um token, uma fronteira) e o boilerplate é consequência do contrato, não descuido.

## População afetada

Quem mantém os módulos do commons e quem lê o painel do Sonar. Ninguém é impedido de usar o
produto; o efeito é sobre o veredito de qualidade.

## Oráculo

Derivado: as regras do MAIA sobre autonomia de módulo (`AGENTS.md` §2) e a medição do próprio
Sonar (componentes e percentuais acima).

## Contraexemplo

Duplicação que o gate deve continuar pegando: dois módulos copiando a mesma regra de negócio, ou o
mesmo bloco de validação repetido dentro de um crate. Desligar a condição pode esconder isso; por
isso a duplicação continua medida e visível no painel, só não bloqueia.

## Alternativa real

1. Manter o gate e reduzir a duplicação gerando o envelope por macro. É viável, mas adiciona um
   crate de macro e uma camada de geração ao caminho mais simples.
2. Compartilhar um único `Error` entre módulos. Rejeitada: contrato não depende de contrato de
   outro módulo.
3. Manter o gate vermelho. Rejeitada: um vermelho permanente e esperado vira ruído e esconde
   regressão real.

## Escolha

Quality gate próprio `AUY way`, atribuído ao projeto: `new_violations > 0`,
`new_security_rating > A`, `new_reliability_rating > A`, `new_maintainability_rating > A`,
`new_security_hotspots_reviewed < 100`. A duplicação não é condição; continua como métrica de
observação no painel.

## Consequência

O gate passa a reprovar por issue, nota de confiabilidade, segurança ou manutenibilidade, e não
por boilerplate estrutural. A duplicação de 4,58% fica registrada e pode ser atacada depois com
macro, se o custo se justificar.

## Não provado

Que a duplicação atual seja inofensiva; que o gate customizado capture tanta regressão quanto o
`Sonar way`; que o perfil `Sonar way comprehensive` seja o adequado a longo prazo.

## Gatilho de reavaliação

Duplicação acima de 10%, duplicação em arquivo que não seja envelope de erro, ou revisão do
modelo de erro do MAIA.
