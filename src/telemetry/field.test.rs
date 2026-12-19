//! Provas da allowlist fechada de campos.

#![allow(
    clippy::expect_used,
    clippy::missing_panics_doc,
    reason = "testes: asserção quebrada é a prova"
)]

use crate::telemetry::field::Field;

#[test]
fn fields_are_closed() {
    assert_eq!(Field::from_key("op"), Some(Field::Op));
    assert_eq!(Field::from_key("error.type"), Some(Field::ErrorType));
    assert_eq!(Field::from_key("security.level"), None);
    assert_eq!(Field::from_key("password"), None);
}

#[test]
fn surface_exports_no_security_field() {
    assert!(
        Field::ALL
            .iter()
            .all(|field| !field.as_str().starts_with("security."))
    );
}
