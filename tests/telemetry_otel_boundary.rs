//! Fronteiras do adaptador: Collector, sem subscriber em biblioteca, sem header no `Config`.

#![allow(
    clippy::expect_used,
    clippy::missing_panics_doc,
    reason = "testes: asserção quebrada é a prova"
)]

use commons_auy::telemetry_otel::{Config, Guard};

#[test]
fn otlp_collector_only() {
    let source = include_str!("../src/telemetry_otel/exporter.rs").to_ascii_lowercase();
    assert!(source.contains("spanexporter::builder"));
    assert!(!source.contains("jaeger"));
    assert!(!source.contains("datadog"));
    assert!(!source.contains("newrelic"));
}

#[test]
fn otlp_no_set_global_default_in_library_modules() {
    let config = include_str!("../src/telemetry_otel/config.rs");
    let guard = include_str!("../src/telemetry_otel/guard.rs");
    assert!(!config.contains("set_global_default"));
    assert!(!guard.contains("set_global_default"));
}

#[test]
fn otlp_no_header_in_config() {
    let source = include_str!("../src/telemetry_otel/config.rs");
    assert!(!source.contains("OTEL_EXPORTER_OTLP_HEADERS"));
}

#[test]
fn otlp_disabled_guard_shuts_down_cleanly() {
    let config = Config::from_values(None, None, None, None, None).expect("sem endpoint");
    assert!(!config.is_enabled());
    assert!(Guard::disabled().shutdown().is_ok());
}
