/// Guard do subscriber instalado no composition root.
use crate::telemetry_otel::error::Error;

#[cfg(feature = "otlp")]
use opentelemetry_sdk::trace::SdkTracerProvider;

/// Guarda o ciclo de vida do subscriber. `Disabled` não possui provider.
#[derive(Debug)]
pub enum Guard {
    /// Sem endpoint: nada foi instalado e nada precisa ser liberado.
    Disabled,
    /// Provider ativo; `shutdown` faz flush com timeout.
    #[cfg(feature = "otlp")]
    Active(SdkTracerProvider),
}

impl Guard {
    /// Telemetria desligada.
    #[must_use]
    pub const fn disabled() -> Self {
        Self::Disabled
    }

    /// Provider ativo, disponível somente com a feature `otlp`.
    #[cfg(feature = "otlp")]
    pub(crate) const fn active(provider: SdkTracerProvider) -> Self {
        Self::Active(provider)
    }

    /// Fecha o exporter com timeout; chamado no desligamento do processo.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::Shutdown`] quando o flush falha.
    #[allow(
        clippy::missing_const_for_fn,
        reason = "com a feature otlp o shutdown chama o provider; a forma sem feature é mantida uniforme"
    )]
    pub fn shutdown(self) -> Result<(), Error> {
        #[cfg(feature = "otlp")]
        match self {
            Self::Disabled => Ok(()),
            Self::Active(provider) => provider
                .shutdown_with_timeout(std::time::Duration::from_secs(5))
                .map_err(|error| Error::Shutdown(format!("{error:?}"))),
        }

        #[cfg(not(feature = "otlp"))]
        match self {
            Self::Disabled => Ok(()),
        }
    }
}
