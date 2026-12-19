#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Id de confirmação: alfabeto e limite.

use crate::agent::Error;
use crate::agent::confirmation_id::ConfirmationId;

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
fn accepts_opaque_ids() -> Result<(), Error> {
    for value in ["a", "A.b_c:d-1"] {
        assert_eq!(ConfirmationId::try_new(value)?.as_str(), value);
    }
    Ok(())
}

#[test]
fn rejects_invalid_confirmation_ids() {
    for value in ["", "a b", "a/b", "a\nb", LONG] {
        assert!(ConfirmationId::try_new(value).is_err(), "aceitou {value:?}");
    }
}
