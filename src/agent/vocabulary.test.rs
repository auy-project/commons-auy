#![allow(
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Vocabulário: derivação total e tokens estáveis.

use alloc::vec::Vec;

use crate::agent::vocabulary::{
    AgentFragment, AgentStreamEvent, AgentToolState, ConfirmationDecision, ConfirmationOutcome,
};

#[test]
fn every_event_names_a_fragment() {
    for event in AgentStreamEvent::ALL {
        assert!(AgentFragment::ALL.contains(&event.fragment()));
    }
}

#[test]
fn interrupt_maps_to_confirmation() {
    assert_eq!(
        AgentStreamEvent::InterruptRequested.fragment(),
        AgentFragment::Confirmation
    );
}

#[test]
fn fragment_tokens_are_stable() {
    let tokens: Vec<&str> = AgentFragment::ALL
        .iter()
        .map(|fragment| fragment.as_str())
        .collect();
    assert_eq!(
        tokens,
        [
            "transcript",
            "tool-card",
            "confirmation",
            "citation",
            "receipt"
        ]
    );
}

#[test]
fn tool_state_tokens_are_stable() {
    let tokens: Vec<&str> = AgentToolState::ALL
        .iter()
        .map(|state| state.as_str())
        .collect();
    assert_eq!(
        tokens,
        [
            "proposed",
            "running",
            "awaiting-confirmation",
            "succeeded",
            "failed"
        ]
    );
}

#[test]
fn decision_and_outcome_tokens_are_stable() {
    assert_eq!(ConfirmationDecision::Accept.as_str(), "accept");
    assert_eq!(ConfirmationDecision::Reject.as_str(), "reject");
    assert_eq!(ConfirmationOutcome::Applied.as_str(), "applied");
    assert_eq!(ConfirmationOutcome::Rejected.as_str(), "rejected");
    assert_eq!(ConfirmationOutcome::Expired.as_str(), "expired");
}
