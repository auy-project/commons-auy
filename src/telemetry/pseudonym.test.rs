//! Vetores públicos de HMAC-SHA256 (RFC 4231, caso 1 e caso 3).

#![allow(
    clippy::expect_used,
    clippy::missing_panics_doc,
    reason = "testes: asserção quebrada é a prova"
)]

use crate::telemetry::pseudonym::{Error, Pseudonym, PseudonymKey};

#[test]
fn pseudonym_hmac_vectors() {
    let key = PseudonymKey::try_new(&[0x0b; 20]).expect("vetor RFC 4231");
    let first = Pseudonym::new(&key, "Hi There");
    assert_eq!(
        first.to_string(),
        "b0344c61d8db38535ca8afceaf0bf12b881dc200c9833da726e9376c2e32cff7"
    );
    let third = Pseudonym::new(&key, "what do ya want for nothing?");
    assert_eq!(
        third.to_string(),
        "6a055afb1295ef9de35605919cbb8f86f51ee183901f001e6dc53ec3d2480ba9"
    );
}

#[test]
fn empty_key_is_rejected() {
    assert!(PseudonymKey::try_new(&[]).is_err());
    assert_eq!(Error::EmptyKey.code(), "telemetry.empty_pseudonym_key");
}

#[test]
fn pseudonym_is_stable_and_opaque() {
    let key = PseudonymKey::try_new(b"chave-de-teste").expect("chave não vazia");
    let value = "cliente-123";
    let first = Pseudonym::new(&key, value).to_string();
    let second = Pseudonym::new(&key, value).to_string();
    assert_eq!(first, second);
    assert!(!first.contains(value));
}
