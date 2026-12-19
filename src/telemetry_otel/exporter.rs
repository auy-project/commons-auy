//! Adaptador OTLP: subscriber e exporter existem somente aqui e só são instalados por `init`.
//!
//! O exporter fala com um Collector; nunca com um backend direto. Headers de autenticação são lidos
//! pelo builder do exporter a partir do ambiente do root e não são copiados para `Config`.

use std::time::Duration;

use opentelemetry::trace::TracerProvider as _;
use opentelemetry::{KeyValue, Value};
use opentelemetry_otlp::{SpanExporter, WithExportConfig};
use opentelemetry_sdk::Resource;
use opentelemetry_sdk::trace::{Sampler as SdkSampler, SdkTracerProvider};
use telemetry_auy::{auy_trace, auy_trace_result};
use tracing_opentelemetry::OpenTelemetryLayer;
use tracing_subscriber::layer::SubscriberExt as _;
use tracing_subscriber::util::SubscriberInitExt as _;
use tracing_subscriber::{EnvFilter, Registry};

use crate::telemetry_otel::Guard;
use crate::telemetry_otel::config::{Config, Sampler};
use crate::telemetry_otel::error::Error;

/// Instala o subscriber uma única vez no composition root.
///
/// Sem endpoint configurado não há subscriber, erro ou socket: devolve `Guard::Disabled`.
///
/// # Errors
///
/// Devolve erro quando o exporter falha, o sampler é inválido ou já há subscriber global.
#[must_use = "guarde o retorno e chame shutdown no desligamento do processo"]
#[allow(
    clippy::needless_pass_by_value,
    reason = "o root entrega a configuração por valor; evitar alias mutável antes de instalar o subscriber"
)]
pub fn init(config: Config) -> Result<Guard, Error> {
    auy_trace_result!(public, "telemetry_otel", "telemetry.otel.init", {
        let Some(endpoint) = config.endpoint() else {
            return Ok(Guard::disabled());
        };
        let exporter = SpanExporter::builder()
            .with_tonic()
            .with_endpoint(endpoint.as_str())
            .with_timeout(Duration::from_secs(10))
            .build()
            .map_err(|error| Error::Exporter(format!("{error:?}")))?;

        let mut attributes = Vec::with_capacity(config.resource().len().saturating_add(1));
        attributes.push(KeyValue::new(
            "service.name",
            Value::from(config.service_name().to_owned()),
        ));
        for (key, value) in config.resource() {
            attributes.push(KeyValue::new(key.clone(), value.clone()));
        }

        let provider = SdkTracerProvider::builder()
            .with_batch_exporter(exporter)
            .with_sampler(sdk_sampler(config.sampler()))
            .with_resource(
                Resource::builder_empty()
                    .with_attributes(attributes)
                    .build(),
            )
            .build();
        let tracer = provider.tracer("auy");
        let layer = OpenTelemetryLayer::new(tracer);
        let filter =
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("auy=debug"));
        let subscriber = Registry::default().with(filter).with(layer);
        if subscriber.try_init().is_err() {
            drop(provider.shutdown_with_timeout(Duration::from_secs(5)));
            return Err(Error::SubscriberAlreadySet);
        }
        Ok(Guard::active(provider))
    })
}

fn sdk_sampler(sampler: Sampler) -> SdkSampler {
    auy_trace!(internal, "telemetry_otel", "telemetry.otel.sampler", {
        match sampler {
            Sampler::ParentBasedAlwaysOn => SdkSampler::ParentBased(Box::new(SdkSampler::AlwaysOn)),
            Sampler::ParentBasedTraceIdRatio(ratio) => {
                SdkSampler::ParentBased(Box::new(SdkSampler::TraceIdRatioBased(ratio)))
            }
        }
    })
}

#[cfg(test)]
mod tests {
    #![allow(
        clippy::missing_panics_doc,
        reason = "teste: asserção quebrada é a prova"
    )]
    use super::*;
    use opentelemetry_sdk::trace::InMemorySpanExporter;

    #[test]
    fn shutdown_reports_already_shutdown() {
        let provider = SdkTracerProvider::builder()
            .with_batch_exporter(InMemorySpanExporter::default())
            .build();
        let timeout = Duration::from_secs(1);
        assert!(provider.shutdown_with_timeout(timeout).is_ok());
        assert!(provider.shutdown_with_timeout(timeout).is_err());
    }
}
