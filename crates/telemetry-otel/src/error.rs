//! Erro do adaptador OTLP, no modelo de erro AUY.

use core::fmt;

/// Erro do adaptador OTLP, no modelo de erro AUY.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Endpoint vazio: telemetria desligada não é erro; endpoint inválido é.
    InvalidEndpoint(String),
    /// Argumento de sampler fora do conjunto fechado.
    InvalidSamplerArg(String),
    /// Falha ao construir o exporter OTLP.
    Exporter(String),
    /// Já existe subscriber global neste processo.
    SubscriberAlreadySet,
    /// Falha no flush final.
    Shutdown(String),
}

impl Error {
    /// Código estável no formato `dominio.fato`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidEndpoint(_) => "telemetry.invalid_otlp_endpoint",
            Self::InvalidSamplerArg(_) => "telemetry.invalid_sampler",
            Self::Exporter(_) => "telemetry.otlp_exporter_failed",
            Self::SubscriberAlreadySet => "telemetry.subscriber_already_set",
            Self::Shutdown(_) => "telemetry.shutdown_failed",
        }
    }

    /// Saída de processo sugerida: `7`, configuração inválida.
    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        7
    }

    /// Nenhuma destas falhas melhora por repetição automática.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        false
    }

    /// Comando que reproduz a falha.
    #[must_use]
    pub const fn reproduce(&self) -> &'static str {
        "cargo test -p telemetry-otel-auy --all-features"
    }

    /// Próximo passo, sem repetir valor sensível.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        match self {
            Self::InvalidEndpoint(_) => {
                "Use https:// ou loopback explícito; sem endpoint, a telemetria fica desligada."
            }
            Self::InvalidSamplerArg(_) => {
                "Use parentbased_always_on ou parentbased_traceidratio com valor entre 0 e 1."
            }
            Self::Exporter(_) => "Confira o Collector e o endpoint antes de iniciar o processo.",
            Self::SubscriberAlreadySet => "Chame init uma única vez, no composition root.",
            Self::Shutdown(_) => "Registre a falha de flush; não tente reinstalar o subscriber.",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidEndpoint(value) => write!(formatter, "endpoint OTLP inválido: {value}"),
            Self::InvalidSamplerArg(value) => write!(formatter, "sampler inválido: {value}"),
            Self::Exporter(value) => write!(formatter, "exporter OTLP falhou: {value}"),
            Self::SubscriberAlreadySet => formatter.write_str("subscriber global já instalado"),
            Self::Shutdown(value) => write!(formatter, "flush final falhou: {value}"),
        }
    }
}

impl std::error::Error for Error {}
