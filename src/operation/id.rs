//! Identidade de operação: `module.operation` com segmentos validados.

use alloc::borrow::Cow;
use alloc::string::String;
use core::fmt;

use crate::operation::error::{Error, IdReason};
use telemetry_auy::{auy_trace, auy_trace_result};

/// Tamanho máximo de um id de operação, em bytes.
pub const MAX_OPERATION_ID_LEN: usize = 128;

/// Nome de módulo validado: um segmento `[a-z][a-z0-9_]*`.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct ModuleName(Cow<'static, str>);

impl ModuleName {
    /// Valida um nome de módulo.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidModuleName`] para vazio, longo demais ou fora do alfabeto.
    pub fn try_new(value: impl Into<Cow<'static, str>>) -> Result<Self, Error> {
        auy_trace_result!(public, "operation", "operation.module.try_new", {
            let value = value.into();
            match validate_segment(&value) {
                Ok(()) => Ok(Self(value)),
                Err(reason) => Err(Error::InvalidModuleName {
                    value: value.into_owned(),
                    reason,
                }),
            }
        })
    }

    /// O nome como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl fmt::Display for ModuleName {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Id de operação validado: `module.operation`, com ao menos dois segmentos.
///
/// O módulo é o primeiro segmento; a operação é o restante, que pode ser qualificado
/// (`router.asset.missing`). O tipo é a única grafia canônica: span, log, tool e evento
/// usam o mesmo texto.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct OperationId {
    module: ModuleName,
    operation: Cow<'static, str>,
    text: String,
}

impl OperationId {
    /// Valida um id `module.operation` com ao menos dois segmentos.
    ///
    /// Módulo e operação viram uma única grafia canônica, reutilizável por span, log, tool e
    /// evento; a operação pode ser qualificada (`router.asset.missing`).
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidOperationId`] para vazio, longo demais, segmento vazio,
    /// caractere fora do alfabeto ou menos de dois segmentos.
    ///
    /// ```
    /// use commons_auy::operation::OperationId;
    ///
    /// let id = OperationId::try_new("router.asset.missing")?;
    /// assert_eq!(id.module().as_str(), "router");
    /// assert_eq!(id.operation(), "asset.missing");
    /// # Ok::<(), commons_auy::operation::Error>(())
    /// ```
    pub fn try_new(value: impl Into<Cow<'static, str>>) -> Result<Self, Error> {
        auy_trace_result!(public, "operation", "operation.id.try_new", {
            let value = value.into();
            match validate_id(&value) {
                Ok(()) => {
                    let (module, operation) = split(&value);
                    Ok(Self {
                        module: ModuleName(Cow::Owned(module)),
                        operation: Cow::Owned(operation),
                        text: value.into_owned(),
                    })
                }
                Err(reason) => Err(Error::InvalidOperationId {
                    value: value.into_owned(),
                    reason,
                }),
            }
        })
    }

    /// O id completo.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// O módulo dono.
    #[must_use]
    pub const fn module(&self) -> &ModuleName {
        &self.module
    }

    /// A operação, sem o prefixo do módulo.
    #[must_use]
    pub fn operation(&self) -> &str {
        self.operation.as_ref()
    }
}

impl fmt::Display for OperationId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// `module.operation`: ao menos dois segmentos válidos e até o limite de bytes.
///
/// # Errors
///
/// Devolve o primeiro [`IdReason`] encontrado: vazio, longo demais, segmento
/// vazio, caractere inválido ou id não qualificado.
fn validate_id(value: &str) -> Result<(), IdReason> {
    auy_trace_result!(internal, "operation", "operation.id.validate", {
        if value.is_empty() {
            return Err(IdReason::Empty);
        }
        if value.len() > MAX_OPERATION_ID_LEN {
            return Err(IdReason::TooLong);
        }
        let mut segments = 0_usize;
        for segment in value.split('.') {
            validate_segment(segment)?;
            segments = segments.saturating_add(1);
        }
        if segments < 2 {
            return Err(IdReason::NotQualified);
        }
        Ok(())
    })
}

/// Um segmento: começa por letra minúscula, segue com `[a-z0-9_]`.
///
/// # Errors
///
/// Devolve [`IdReason::EmptySegment`] para segmento vazio e
/// [`IdReason::InvalidChar`] para o primeiro byte fora do formato.
fn validate_segment(segment: &str) -> Result<(), IdReason> {
    auy_trace_result!(internal, "operation", "operation.id.validate_segment", {
        let mut bytes = segment.bytes();
        match bytes.next() {
            Some(first) if first.is_ascii_lowercase() => {}
            Some(_) => return Err(IdReason::InvalidChar),
            None => return Err(IdReason::EmptySegment),
        }
        for byte in bytes {
            if !(byte == b'_' || byte.is_ascii_digit() || byte.is_ascii_lowercase()) {
                return Err(IdReason::InvalidChar);
            }
        }
        Ok(())
    })
}

fn split(value: &str) -> (String, String) {
    auy_trace!(internal, "operation", "operation.id.split", {
        match value.split_once('.') {
            Some((module, operation)) => (module.into(), operation.into()),
            None => (value.into(), String::new()),
        }
    })
}

#[cfg(test)]
#[path = "id.test.rs"]
mod tests;
