#![allow(
    clippy::missing_panics_doc,
    reason = "teste: asserção quebrada é a prova"
)]

#[test]
fn boundary_no_global_subscriber() {
    let library = include_str!("lib.rs");
    let clock = include_str!("clock.rs");
    for source in [library, clock] {
        assert!(!source.contains("set_global_default"));
        assert!(!source.contains("SubscriberInitExt"));
    }
}
