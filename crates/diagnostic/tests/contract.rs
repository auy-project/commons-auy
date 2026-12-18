#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Contrato público: o envelope se monta com partes validadas e se ordena sozinho.

use diagnostic_auy::{
    Code, Diagnostic, DiagnosticInput, DiagnosticList, Error, Hint, Message, Reproduce,
    Retryability, Severity,
};

fn envelope(
    code: &'static str,
    message: &'static str,
    severity: Severity,
) -> Result<Diagnostic, Error> {
    Ok(Diagnostic::from_input(DiagnosticInput {
        code: Code::try_new(code)?,
        message: Message::try_new(message)?,
        reproduce: Reproduce::try_new("cargo test -p diagnostic-auy")?,
        hint: Some(Hint::try_new("Corrija a entrada.")?),
        severity,
        retryable: Retryability::Timeout,
    }))
}

#[test]
fn list_orders_by_severity_then_code() -> Result<(), Error> {
    let mut list = DiagnosticList::new();
    list.push(envelope("route.mismatch", "confusa", Severity::Warning)?);
    list.push(envelope("asset.missing", "faltando", Severity::Error)?);
    let codes: Vec<&str> = list.iter().map(|item| item.code().as_str()).collect();
    assert_eq!(codes, ["asset.missing", "route.mismatch"]);
    Ok(())
}

#[test]
fn error_exposes_envelope() {
    let error = Error::InvalidHint(diagnostic_auy::TextReason::Empty);
    assert_eq!(error.code(), "diagnostic.invalid_hint");
    assert_eq!(error.exit_code(), 2);
    assert!(!error.retryable());
    assert_eq!(error.reproduce(), "cargo test -p diagnostic-auy");
    assert!(!error.hint().is_empty());
}

#[test]
fn only_timeout_is_retryable() {
    assert!(Retryability::Timeout.is_retryable());
    assert!(!Retryability::No.is_retryable());
}
