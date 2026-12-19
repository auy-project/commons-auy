#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Idioma: formato BCP 47 e limites.

use crate::semantic::TextReason;
use crate::semantic::lang::Lang;

#[test]
fn accepts_bcp47_tags() -> Result<(), TextReason> {
    for value in ["pt-BR", "en", "zh-Hans", "es-419"] {
        assert_eq!(Lang::try_new(value)?.as_str(), value);
    }
    Ok(())
}

#[test]
fn rejects_invalid_langs() {
    for value in ["", "pt--BR", "-pt", "pt-", "pt_BR", "123"] {
        assert!(Lang::try_new(value).is_err(), "aceitou {value:?}");
    }
}
