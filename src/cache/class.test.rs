#![allow(
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Classe de cache: totalidade e limites.

use crate::cache::class::CacheClass;

#[test]
fn no_store_never_revalidates() {
    assert!(!CacheClass::NoStore.allows_revalidation());
}

#[test]
fn public_and_private_allow_revalidation() {
    assert!(CacheClass::Public.allows_revalidation());
    assert!(CacheClass::Private.allows_revalidation());
}

#[test]
fn public_is_not_immutable() {
    for class in [CacheClass::Public, CacheClass::Private] {
        assert!(!class.cache_control().contains("max-age"));
        assert!(!class.cache_control().contains("immutable"));
    }
}

#[test]
fn every_class_has_header() {
    for class in CacheClass::ALL {
        assert!(!class.cache_control().is_empty());
    }
}
