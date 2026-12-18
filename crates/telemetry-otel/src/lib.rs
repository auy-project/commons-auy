//! Adaptador OTLP opcional das libs AUY.
//!
//! Este crate é o único lugar do workspace que pode depender de `opentelemetry`, `opentelemetry-otlp`,
//! `tracing-opentelemetry` e `tracing-subscriber`. Mesmo assim, nenhum subscriber é instalado por
//! importação: [`init`] é explícito e deve ser chamado uma vez pelo composition root.
//!
//! Sem a feature `otlp`, o crate expõe configuração e `Guard::Disabled`, sem custo de runtime.
//! Com a feature, o exporter usa gRPC (`grpc-tonic`) e fala apenas com um Collector.

/// Configuração lida apenas pelo composition root.
pub mod config;
/// Erro do adaptador, no modelo AUY.
pub mod error;
/// Guard do subscriber instalado no root.
pub mod guard;

#[cfg(feature = "otlp")]
mod exporter;

pub use config::{Config, Endpoint, Sampler};
pub use error::Error;
pub use guard::Guard;

#[cfg(feature = "otlp")]
pub use exporter::init;
