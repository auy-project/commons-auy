# commons-auy

Caminho canônico para o código reutilizável entre as libs AUY. Onze crates pequenos, cada um com um
contrato próprio: erro, identidade de operação, nó semântico, auditoria, paridade, tabela gerada,
cache, política de confiança, vocabulário de agente, instrumentação e export OTLP opcional.

```sh
./tools/verify.sh
```

## Comece por aqui

- [Resumo de uso](docs/usage/README.md) — qual crate usar e como compor.
- [Índice para agentes](llms.txt) · [Contexto completo](llms-full.txt).
- [Contrato do workspace](MODULE.md).

Cada crate tem `USAGE.md`, `llms-full.txt`, `MODULE.md`, `README.md` enxuto e `CHANGELOG.md`.
Desenho e decisões ficam em [`docs/`](docs/); o `README.md` não repete o contrato.

Licença: Apache-2.0 OU MIT. Versão `0.1.0` fechada nesta revisão; publicação no crates.io é o próximo passo.
