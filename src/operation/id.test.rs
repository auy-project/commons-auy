#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Identidade de operação: formato fechado e derivação única.

use proptest::prelude::*;

use crate::operation::id::{ModuleName, OperationId};
use crate::operation::{Error, MAX_OPERATION_ID_LEN};

#[test]
fn accepts_qualified_ids() -> Result<(), Error> {
    for value in ["router.search", "router.asset.missing", "a.b_c1"] {
        let id = OperationId::try_new(value)?;
        assert_eq!(id.as_str(), value);
    }
    Ok(())
}

#[test]
fn splits_module_and_operation() -> Result<(), Error> {
    let id = OperationId::try_new("router.search")?;
    assert_eq!(id.module().as_str(), "router");
    assert_eq!(id.operation(), "search");
    Ok(())
}

#[test]
fn rejects_invalid_ids() {
    for value in [
        "",
        "search",
        "Router.Search",
        ".search",
        "router.",
        "router..search",
        "router search",
        "1router.search",
    ] {
        assert!(OperationId::try_new(value).is_err(), "aceitou {value:?}");
    }
}

#[test]
fn rejects_invalid_module_names() {
    for value in ["", "Router", "1router", "router search"] {
        assert!(ModuleName::try_new(value).is_err(), "aceitou {value:?}");
    }
}

proptest! {
    #[test]
    fn accepted_ids_are_qualified(raw in ".{0,140}") {
        if let Ok(id) = OperationId::try_new(raw) {
            let text = id.as_str();
            let every_segment_starts_lowercase = text
                .split('.')
                .all(|segment| segment.starts_with(|c: char| c.is_ascii_lowercase()));
            prop_assert!(text.len() <= MAX_OPERATION_ID_LEN);
            prop_assert!(text.split('.').count() >= 2);
            prop_assert!(every_segment_starts_lowercase);
        }
    }
}

#[test]
fn error_exposes_envelope() {
    let result = OperationId::try_new("search");
    assert!(result.is_err());
    if let Err(error) = result {
        assert_eq!(error.code(), "operation.invalid_id");
        assert_eq!(error.exit_code(), 2);
        assert!(!error.retryable());
        assert_eq!(error.reproduce(), "cargo test -p commons-auy");
        assert!(!error.hint().is_empty());
    }
}
