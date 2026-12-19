//! Provas de redação fail-closed e de ausência de PII.

#![allow(
    clippy::expect_used,
    clippy::missing_panics_doc,
    reason = "testes: asserção quebrada é a prova"
)]

use crate::telemetry::field::Field;
use crate::telemetry::policy::{PolicyFields, RedactionPolicy};

#[test]
fn policy_unknown_field_dropped() {
    let policy = RedactionPolicy::default();
    assert!(policy.project("password", "hunter2").is_none());
    assert!(!PolicyFields::default().allows_key("authorization"));
    assert!(policy.project("op", "router.mount").is_some());
}

#[test]
fn golden_no_raw_pii() {
    let secret = "user@example.com";
    let projected = RedactionPolicy::default()
        .project("error.type", secret)
        .expect("error.type está na allowlist");
    assert!(projected.is_redacted());
    let rendered = projected.to_string();
    assert!(!rendered.contains(secret));
    assert!(!rendered.contains('@'));
}

#[test]
fn policy_subset_is_explicit() {
    let fields = PolicyFields::new(&[Field::Op]);
    let policy = RedactionPolicy::new(fields);
    assert!(policy.project("op", "router.mount").is_some());
    assert!(policy.project("outcome", "ok").is_none());
}
