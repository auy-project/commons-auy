#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Relatório: ordem determinística e prioridade declarada.

use alloc::vec::Vec;

use crate::audit::Error;
use crate::audit::report::{Finding, Report, Severity};
use crate::audit::rule::RuleId;

fn rules() -> Result<(RuleId, RuleId, RuleId), Error> {
    Ok((
        RuleId::try_new("a_one")?,
        RuleId::try_new("b_two")?,
        RuleId::try_new("z_unknown")?,
    ))
}

#[test]
fn ordered_is_permutation_invariant() -> Result<(), Error> {
    let (first, second, _) = rules()?;
    let order = [first, second];
    let findings = [
        Finding::new(second, 10, Severity::Warning),
        Finding::new(first, 10, Severity::Error),
        Finding::new(first, 0, Severity::Error),
    ];

    let mut forward = Report::new();
    for finding in findings {
        forward.push(finding);
    }
    let mut backward = Report::new();
    for finding in findings.iter().rev() {
        backward.push(*finding);
    }

    assert_eq!(forward.ordered(&order), backward.ordered(&order));
    Ok(())
}

#[test]
fn offset_comes_before_rule_order() -> Result<(), Error> {
    let (first, second, _) = rules()?;
    let mut report = Report::new();
    report.push(Finding::new(second, 0, Severity::Warning));
    report.push(Finding::new(first, 10, Severity::Error));
    let ordered = report.ordered(&[first, second]);
    assert_eq!(ordered.first().map(|finding| finding.offset()), Some(0));
    Ok(())
}

#[test]
fn unknown_rule_comes_last() -> Result<(), Error> {
    let (first, second, unknown) = rules()?;
    let mut report = Report::new();
    report.push(Finding::new(unknown, 5, Severity::Warning));
    report.push(Finding::new(second, 5, Severity::Warning));
    report.push(Finding::new(first, 5, Severity::Warning));
    let ordered = report.ordered(&[first, second]);
    let names: Vec<&str> = ordered
        .iter()
        .map(|finding| finding.rule().as_str())
        .collect();
    assert_eq!(names, ["a_one", "b_two", "z_unknown"]);
    Ok(())
}

#[test]
fn len_tracks_pushes() -> Result<(), Error> {
    let (first, _, _) = rules()?;
    let mut report = Report::new();
    assert!(report.is_empty());
    report.push(Finding::new(first, 1, Severity::Error));
    assert_eq!(report.len(), 1);
    assert!(!report.is_empty());
    Ok(())
}
