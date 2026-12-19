//! Provas de configuração fail-closed do adaptador.

#![allow(
    clippy::expect_used,
    clippy::missing_panics_doc,
    reason = "testes: asserção quebrada é a prova"
)]

use crate::telemetry_otel::config::{Config, Endpoint, Sampler};

#[test]
fn otlp_disabled_without_endpoint() {
    let config = Config::from_values(None, None, None, None, None).expect("config sem endpoint");
    assert!(!config.is_enabled());
    assert_eq!(config.sampler(), Sampler::ParentBasedAlwaysOn);
}

#[test]
fn otlp_endpoint_validation() {
    assert!(Endpoint::try_new("https://collector.example:4317").is_ok());
    assert!(Endpoint::try_new("http://localhost:4317").is_ok());
    assert!(Endpoint::try_new("http://127.0.0.1:4317").is_ok());
    assert!(Endpoint::try_new("http://[::1]:4317").is_ok());
    assert!(Endpoint::try_new("http://collector.example:4317").is_err());
    assert!(Endpoint::try_new("https://user@collector.example:4317").is_err());
    assert!(Endpoint::try_new("collector.example:4317").is_err());
}

#[test]
fn otlp_sampler_is_closed() {
    let config = Config::from_values(
        Some("https://collector.example:4317"),
        None,
        None,
        Some("parentbased_traceidratio"),
        Some("0.1"),
    )
    .expect("sampler válido");
    assert_eq!(config.sampler(), Sampler::ParentBasedTraceIdRatio(0.1));
    assert!(Config::from_values(None, None, None, Some("tail_sampling"), None).is_err());
    assert!(
        Config::from_values(
            None,
            None,
            None,
            Some("parentbased_traceidratio"),
            Some("2")
        )
        .is_err()
    );
}

#[test]
fn otlp_resource_attributes_are_allowlisted() {
    let config = Config::from_values(
        None,
        Some("auy-router"),
        Some("deployment.environment.name=prod,password=hunter2,service.version=1.0"),
        None,
        None,
    )
    .expect("atributos válidos");
    assert_eq!(config.service_name(), "auy-router");
    assert_eq!(config.resource().len(), 2);
    assert!(
        config
            .resource()
            .iter()
            .all(|(key, _)| key.starts_with("deployment.") || key == "service.version")
    );
}
