//! Adaptador OTLP opcional das libs AUY.
//!
//! Este módulo é o único lugar do crate que pode depender de `opentelemetry`,
//! `opentelemetry-otlp`, `tracing-opentelemetry` e `tracing-subscriber`. Mesmo assim, nenhum
//! subscriber é instalado por importação: `init` é explícito e deve ser chamado uma vez pelo
//! composition root.
//! Sem a feature `otlp`, o módulo expõe configuração e `Guard::Disabled`, sem custo de runtime.
//! Com a feature, o exporter usa gRPC (`grpc-tonic`) e fala apenas com um Collector.

/// Configuração lida apenas pelo composition root.
mod config;
/// Erro do adaptador, no modelo AUY.
mod error;
/// Guard do subscriber instalado no root.
mod guard;

#[cfg(feature = "otlp")]
mod exporter;

pub use config::{Config, Endpoint, Sampler};
pub use error::Error;
pub use guard::Guard;

#[cfg(feature = "otlp")]
pub use exporter::init;
