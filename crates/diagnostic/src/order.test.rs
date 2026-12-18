#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Ordem canônica da lista.

use crate::code::Code;
use crate::diagnostic::{Diagnostic, DiagnosticInput};
use crate::error::Error;
use crate::hint::Hint;
use crate::message::Message;
use crate::order::DiagnosticList;
use crate::reproduce::Reproduce;
use crate::severity::{Retryability, Severity};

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
        retryable: Retryability::No,
    }))
}

#[test]
fn push_orders_by_severity_then_code() -> Result<(), Error> {
    let mut list = DiagnosticList::new();
    list.push(envelope("route.mismatch", "confusa", Severity::Warning)?);
    list.push(envelope("asset.missing", "faltando", Severity::Error)?);
    list.push(envelope("asset.conflict", "conflito", Severity::Error)?);
    let codes: alloc::vec::Vec<&str> = list.iter().map(|item| item.code().as_str()).collect();
    assert_eq!(codes, ["asset.conflict", "asset.missing", "route.mismatch"]);
    Ok(())
}

#[test]
fn push_is_permutation_invariant() -> Result<(), Error> {
    let first = envelope("b.one", "um", Severity::Warning)?;
    let second = envelope("a.two", "dois", Severity::Error)?;
    let third = envelope("b.three", "três", Severity::Warning)?;

    let mut forward = DiagnosticList::new();
    forward.push(first.clone());
    forward.push(second.clone());
    forward.push(third.clone());

    let mut backward = DiagnosticList::new();
    backward.push(third);
    backward.push(first);
    backward.push(second);

    assert_eq!(forward.as_slice(), backward.as_slice());
    Ok(())
}

#[test]
fn len_tracks_pushes() -> Result<(), Error> {
    let mut list = DiagnosticList::new();
    assert!(list.is_empty());
    list.push(envelope("a.one", "um", Severity::Error)?);
    list.push(envelope("a.two", "dois", Severity::Error)?);
    assert_eq!(list.len(), 2);
    assert!(!list.is_empty());
    Ok(())
}
