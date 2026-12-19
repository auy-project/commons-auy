//! Configuração lida apenas pelo composition root.
//!
//! Nenhum tipo aqui lê `OTEL_*` por iniciativa própria: [`Config::from_env`] é chamada explícita
//! do binário. Headers de autenticação não são armazenados — o exporter os lê do ambiente e nunca
//! os revela.

use telemetry_auy::auy_trace_result;

use crate::telemetry_otel::error::Error;

/// Endpoint do Collector, nunca de um backend direto.
#[derive(Clone, PartialEq, Eq)]
pub struct Endpoint(String);

impl Endpoint {
    /// Aceita `https://...` ou loopback explícito em `http://`.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidEndpoint`] para esquema, host ou forma inválidos.
    pub fn try_new(value: &str) -> Result<Self, Error> {
        auy_trace_result!(public, "telemetry_otel", "telemetry.otel.endpoint", {
            validate_endpoint(value)?;
            Ok(Self(value.trim().to_owned()))
        })
    }

    /// Texto do endpoint para o exporter.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl core::fmt::Debug for Endpoint {
    fn fmt(&self, formatter: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Valida o endpoint antes de qualquer socket ser aberto.
///
/// # Errors
///
/// Devolve [`Error::InvalidEndpoint`] para esquema, host ou forma inválidos.
fn validate_endpoint(value: &str) -> Result<(), Error> {
    let trimmed = value.trim();
    let invalid = || Error::InvalidEndpoint(value.to_owned());
    if trimmed.is_empty() || trimmed.chars().any(char::is_whitespace) || trimmed.contains('@') {
        return Err(invalid());
    }
    let Some((scheme, rest)) = trimmed.split_once("://") else {
        return Err(invalid());
    };
    match scheme {
        "https" => {}
        "http" if is_loopback(rest) => {}
        _ => return Err(invalid()),
    }
    if rest.is_empty() || rest.ends_with(':') || rest.contains('/') || rest.contains('?') {
        return Err(invalid());
    }
    Ok(())
}

fn is_loopback(rest: &str) -> bool {
    let host = rest.strip_prefix('[').map_or_else(
        || rest.split_once(':').map_or(rest, |(host, _)| host),
        |inner| inner.split_once(']').map_or(rest, |(host, _)| host),
    );
    matches!(host, "localhost" | "127.0.0.1" | "::1")
}

/// Política de amostragem head, parent-based.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sampler {
    /// Sempre amostra traços sem parent.
    ParentBasedAlwaysOn,
    /// Amostra uma fração determinística de traços sem parent.
    ParentBasedTraceIdRatio(f64),
}

/// Configuração explícita do adaptador.
#[derive(Clone, Debug, PartialEq)]
pub struct Config {
    endpoint: Option<Endpoint>,
    service_name: String,
    resource: Vec<(String, String)>,
    sampler: Sampler,
}

impl Config {
    /// Constrói a configuração a partir de valores já obtidos pelo root.
    ///
    /// # Errors
    ///
    /// Devolve erro para endpoint ou sampler inválidos.
    #[allow(
        clippy::too_many_arguments,
        reason = "são as cinco variáveis canônicas de OTEL_*"
    )]
    pub fn from_values(
        endpoint: Option<&str>,
        service_name: Option<&str>,
        resource_attributes: Option<&str>,
        sampler: Option<&str>,
        sampler_arg: Option<&str>,
    ) -> Result<Self, Error> {
        auy_trace_result!(public, "telemetry_otel", "telemetry.otel.config", {
            let endpoint = endpoint.map(Endpoint::try_new).transpose()?;
            let service_name = service_name.unwrap_or("auy").to_owned();
            let mut resource = Vec::new();
            if let Some(attributes) = resource_attributes {
                for entry in attributes.split(',') {
                    let Some((key, value)) = entry.split_once('=') else {
                        continue;
                    };
                    let key = key.trim();
                    if !matches!(
                        key,
                        "service.name" | "service.version" | "deployment.environment.name"
                    ) {
                        continue;
                    }
                    if key == "service.name" && service_name != "auy" {
                        continue;
                    }
                    resource.push((key.to_owned(), value.trim().to_owned()));
                }
            }
            Ok(Self {
                endpoint,
                service_name,
                resource,
                sampler: parse_sampler(sampler, sampler_arg)?,
            })
        })
    }

    /// Lê as variáveis canônicas de ambiente. Só o root deve chamar.
    ///
    /// # Errors
    ///
    /// Devolve erro para endpoint ou sampler inválidos.
    #[allow(
        clippy::disallowed_methods,
        reason = "este é o adaptador de root; OTEL_* é lido aqui e nunca em biblioteca"
    )]
    pub fn from_env() -> Result<Self, Error> {
        auy_trace_result!(
            public,
            "telemetry_otel",
            "telemetry.otel.config.from_env",
            {
                let endpoint = std::env::var("OTEL_EXPORTER_OTLP_ENDPOINT").ok();
                let service_name = std::env::var("OTEL_SERVICE_NAME").ok();
                let resource = std::env::var("OTEL_RESOURCE_ATTRIBUTES").ok();
                let sampler = std::env::var("OTEL_TRACES_SAMPLER").ok();
                let sampler_arg = std::env::var("OTEL_TRACES_SAMPLER_ARG").ok();
                Self::from_values(
                    endpoint.as_deref(),
                    service_name.as_deref(),
                    resource.as_deref(),
                    sampler.as_deref(),
                    sampler_arg.as_deref(),
                )
            }
        )
    }

    /// `false` quando não há endpoint: a telemetria fica desligada, sem erro.
    #[must_use]
    pub const fn is_enabled(&self) -> bool {
        self.endpoint.is_some()
    }

    /// Endpoint do Collector, quando configurado.
    #[must_use]
    pub const fn endpoint(&self) -> Option<&Endpoint> {
        self.endpoint.as_ref()
    }

    /// Nome do serviço nos atributos de recurso.
    #[must_use]
    pub fn service_name(&self) -> &str {
        &self.service_name
    }

    /// Atributos de resource permitidos.
    #[must_use]
    pub fn resource(&self) -> &[(String, String)] {
        &self.resource
    }

    /// Sampler head.
    #[must_use]
    pub const fn sampler(&self) -> Sampler {
        self.sampler
    }
}

/// Converte o nome e o argumento do sampler para o conjunto fechado.
///
/// # Errors
///
/// Devolve [`Error::InvalidSamplerArg`] para nome desconhecido ou taxa fora de `[0,1]`.
fn parse_sampler(name: Option<&str>, arg: Option<&str>) -> Result<Sampler, Error> {
    auy_trace_result!(
        internal,
        "telemetry_otel",
        "telemetry.otel.config.sampler",
        {
            match name.unwrap_or("parentbased_always_on") {
                "parentbased_always_on" => Ok(Sampler::ParentBasedAlwaysOn),
                "parentbased_traceidratio" => {
                    let raw = arg.unwrap_or("1");
                    let ratio: f64 = raw
                        .parse()
                        .map_err(|_| Error::InvalidSamplerArg(raw.to_owned()))?;
                    if !(0.0..=1.0).contains(&ratio) {
                        return Err(Error::InvalidSamplerArg(raw.to_owned()));
                    }
                    Ok(Sampler::ParentBasedTraceIdRatio(ratio))
                }
                other => Err(Error::InvalidSamplerArg(other.to_owned())),
            }
        }
    )
}

#[cfg(test)]
#[path = "config.test.rs"]
mod tests;
