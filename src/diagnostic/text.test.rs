#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Regra de texto: aceita uma linha limitada, recusa controle e vazio.

use proptest::prelude::*;

use crate::diagnostic::Error;
use crate::diagnostic::text::validate;

const LIMIT: usize = 32;

#[test]
fn accepts_single_line() -> Result<(), Error> {
    for value in ["a", "texto com espaço", "acentuação é válida", "≤ 32 bytes"] {
        validate(value, LIMIT).map_err(Error::InvalidHint)?;
    }
    Ok(())
}

#[test]
fn rejects_control_and_empty() {
    for value in ["", "\n", "a\nb", "a\tb", "a\rb", "a\u{7f}b"] {
        assert!(validate(value, LIMIT).is_err(), "aceitou {value:?}");
    }
    assert!(validate(&"a".repeat(LIMIT.saturating_add(1)), LIMIT).is_err());
}

proptest! {
    #[test]
    fn accepted_text_is_bounded(raw in ".{0,60}") {
        if validate(&raw, LIMIT).is_ok() {
            prop_assert!(!raw.is_empty());
            prop_assert!(raw.len() <= LIMIT);
            prop_assert!(!raw.bytes().any(|byte| byte < 0x20 || byte == 0x7f));
        }
    }
}
