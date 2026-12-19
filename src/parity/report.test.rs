#![allow(
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Paridade: totalidade da comparação e limites do relatório.

use crate::parity::report::{ParityMode, ParityOutcome, ParityReport, first_difference};

#[test]
fn identical_bytes_are_equal() {
    let report = ParityReport::compare_bytes(b"<p>a</p>", b"<p>a</p>");
    assert!(report.is_equal());
    assert_eq!(report.mode(), ParityMode::Bytes);
    assert_eq!(report.expected_len(), 8);
    assert_eq!(report.actual_len(), 8);
}

#[test]
fn different_bytes_report_lengths() {
    let report = ParityReport::compare_bytes(b"<p>a</p>", b"<p>b</p>");
    assert!(!report.is_equal());
    assert_eq!(report.outcome(), ParityOutcome::Different);
    assert_eq!(report.expected_len(), 8);
    assert_eq!(report.actual_len(), 8);
}

#[test]
fn dom_never_claims_bytes() {
    let report = ParityReport::compare_dom(ParityOutcome::Equal);
    assert_eq!(report.mode(), ParityMode::Dom);
    assert_eq!(report.expected_len(), 0);
    assert_eq!(report.actual_len(), 0);
}

#[test]
fn manual_is_not_equal() {
    let report = ParityReport::manual();
    assert_eq!(report.outcome(), ParityOutcome::Manual);
    assert!(!report.is_equal());
}

#[test]
fn first_difference_points_to_the_divergence() {
    assert_eq!(first_difference(b"abc", b"abc"), None);
    assert_eq!(first_difference(b"abc", b"azc"), Some(1));
    assert_eq!(first_difference(b"abc", b"ab"), Some(2));
    assert_eq!(first_difference(b"ab", b"abc"), Some(2));
}
