# commons_auy::diagnostic — guia de uso

Envelope único de erro das libs AUY. Use quando uma operação precisa devolver uma falha estável para
máquina (`code`) e segura para pessoa (`message`, `reproduce`, `hint`), com ordem determinística
quando há vários diagnósticos.

## Quando usar

- Num crate AUY que expõe `Result`: o `Error` do próprio contrato já segue este modelo.
- Num adaptador que serializa falha em JSON, CLI ou log estruturado: o mesmo envelope atravessa as
  superfícies.
- Quando existem vários achados e a ordem de entrada não pode influenciar a saída.

Não use para transportar segredo, executar o comando de reprodução nem como selo de conformidade. O
crate valida forma; a redação do conteúdo é do produtor.

## Instalação

```toml
[dependencies]
commons-auy = "0.1.0"
```

Com `features = ["diag-macro"]`, `diag_compile_error!(code, message, reproduce, hint)` renderiza o
mesmo envelope em `compile_error!`: a falha conhecida no fonte chega ao desenvolvedor antes da
compilação terminar.

## Caminho correto

Construa cada parte pelo construtor validado e monte o envelope uma vez:

```rust
use commons_auy::diagnostic::{
    Code, Diagnostic, DiagnosticInput, Hint, Message, Reproduce, Retryability, Severity,
};

fn build() -> Result<Diagnostic, commons_auy::diagnostic::Error> {
    let envelope = Diagnostic::from_input(DiagnosticInput {
        code: Code::try_new("asset.missing")?,
        message: Message::try_new("Chave de asset ausente no manifesto.")?,
        reproduce: Reproduce::try_new("cargo test -p commons-auy")?,
        hint: Some(Hint::try_new("Declare a chave no manifesto do crate.")?),
        severity: Severity::Error,
        retryable: Retryability::No,
    });
    Ok(envelope)
}
```

Os construtores são os pontos de validação — não existe atalho com `&str` cru.

Para listas, use `DiagnosticList`: `push` insere na posição canônica. Não ordene na saída e não
guarde achados em `HashMap` — a ordem seria a do hasher.

## Erro do contrato

`Error` expõe `code()`, `exit_code()`, `retryable()`, `reproduce()` e `hint()`. O código é estável e
o comando de reprodução deve existir no ambiente do chamador (`commands.live`). Só timeout é
retentável; validação que falha de novo não deve virar retry.

## Integração

- `commons_auy::operation::OperationId` fornece o nome `module.operation` que aparece no `code`.
- `commons_auy::telemetry` instrumenta `Code::try_new`, os validadores internos e `DiagnosticList::push`
  com spans `DEBUG` em `auy-diagnostic` e `auy-diagnostic.internal`.
- O subscriber é instalado somente no binário; bibliotecas apenas emitem.

## Invariantes verificadas

`diagnostic.code_closed` · `diagnostic.single_line` · `diagnostic.order_deterministic` ·
`diagnostic.retryable_timeout_only` · `diagnostic.error_envelope`.

## Não fazer

- Não aceitar `&str` arbitrário em campo do envelope.
- Não repetir valor sensível em mensagem, dica ou reprodução.
- Não confundir severidade com retentativa.
- Não transformar o envelope em prova de correção de domínio.

## Verificação

```sh
cargo test -p commons-auy
cargo clippy -p commons-auy --all-targets -- -D warnings
```

Contrato completo: [`MODULE.md`](MODULE.md). Uso no conjunto: [docs/usage](../../docs/usage/).
