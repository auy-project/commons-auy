#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Registro de política: campos obrigatórios e limites.

use crate::trust::Error;
use crate::trust::policy::{Owner, PolicyRecord};

#[test]
fn accepts_complete_record() -> Result<(), Error> {
    let policy = PolicyRecord::try_new("auy-router", "2026-12-18", "novo tipo aceito")?;
    assert_eq!(policy.owner().as_str(), "auy-router");
    assert_eq!(policy.allowlist_version(), "2026-12-18");
    assert_eq!(policy.revalidate_on(), "novo tipo aceito");
    Ok(())
}

#[test]
fn rejects_empty_owner() {
    assert!(PolicyRecord::try_new("", "v1", "gatilho").is_err());
    assert!(Owner::try_new("").is_err());
}

#[test]
fn rejects_multiline_trigger() {
    assert!(PolicyRecord::try_new("auy-router", "v1", "linha\noutra").is_err());
}

#[test]
fn error_exposes_envelope() {
    let result = PolicyRecord::try_new("", "v1", "gatilho");
    assert!(result.is_err());
    if let Err(error) = result {
        assert_eq!(error.code(), "trust.invalid_owner");
        assert_eq!(error.exit_code(), 2);
        assert!(!error.retryable());
        assert_eq!(error.reproduce(), "cargo test -p commons-auy");
        assert!(!error.hint().is_empty());
    }
}
