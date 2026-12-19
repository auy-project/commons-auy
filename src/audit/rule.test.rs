#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Nome de regra: alfabeto fechado e limite.

use crate::audit::Error;
use crate::audit::rule::RuleId;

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
fn accepts_rule_names() -> Result<(), Error> {
    for value in ["main_unique", "a", "h1_present"] {
        assert_eq!(RuleId::try_new(value)?.as_str(), value);
    }
    Ok(())
}

#[test]
fn rejects_invalid_rules() {
    for value in ["", "Main", "1main", "main-rule", "main rule", LONG] {
        assert!(RuleId::try_new(value).is_err(), "aceitou {value:?}");
    }
}

#[test]
fn error_exposes_envelope() {
    let result = RuleId::try_new("Main");
    assert!(result.is_err());
    if let Err(error) = result {
        assert_eq!(error.code(), "audit.invalid_rule");
        assert_eq!(error.exit_code(), 2);
        assert!(!error.retryable());
        assert_eq!(error.reproduce(), "cargo test -p commons-auy");
        assert!(!error.hint().is_empty());
    }
}
