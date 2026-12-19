#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Id de ferramenta: alfabeto e limite.

use crate::agent::Error;
use crate::agent::tool_id::ToolId;

/// Sessenta e cinco bytes: acima do limite, sem alocação em teste.
const LONG: &str = concat!(
    "aaaaaaaaaa",
    "aaaaaaaaaa",
    "aaaaaaaaaa",
    "aaaaaaaaaa",
    "aaaaaaaaaa",
    "aaaaaaaaaa",
    "aaaaaaaaaa",
);

#[test]
fn accepts_tool_ids() -> Result<(), Error> {
    for value in ["search", "a-b_1"] {
        assert_eq!(ToolId::try_new(value)?.as_str(), value);
    }
    Ok(())
}

#[test]
fn rejects_invalid_tool_ids() {
    for value in ["", "a.b", "a b", "a/b", LONG] {
        assert!(ToolId::try_new(value).is_err(), "aceitou {value:?}");
    }
}

#[test]
fn error_exposes_envelope() {
    let result = ToolId::try_new("a b");
    assert!(result.is_err());
    if let Err(error) = result {
        assert_eq!(error.code(), "agent.invalid_tool_id");
        assert_eq!(error.exit_code(), 2);
        assert!(!error.retryable());
        assert_eq!(error.reproduce(), "cargo test -p commons-auy");
        assert!(!error.hint().is_empty());
    }
}
