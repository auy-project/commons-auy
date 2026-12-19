//! Id de ferramenta exposta, derivado do id da operação pelo adaptador.

use alloc::string::String;
use core::fmt;

use crate::agent::error::{Error, IdReason};
use telemetry_auy::auy_trace_result;

/// Tamanho máximo de um id, em bytes.
pub(super) const MAX_TOOL_ID_LEN: usize = 64;

/// Identificador de ferramenta: 1–64 bytes em `[A-Za-z0-9_-]`.
///
/// O tipo só impede que um `&str` arbitrário vire `toolname`; comparar com o registro de
/// operações é do adaptador.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ToolId(String);

impl ToolId {
    /// Valida um id.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidToolId`] para vazio, acima do limite ou fora do alfabeto.
    pub fn try_new(value: impl Into<String>) -> Result<Self, Error> {
        auy_trace_result!(public, "agent", "agent.tool.try_new", {
            let value = value.into();
            match validate(&value) {
                Ok(()) => Ok(Self(value)),
                Err(reason) => Err(Error::InvalidToolId(reason)),
            }
        })
    }

    /// O id como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ToolId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}

/// 1–64 bytes em `[A-Za-z0-9_-]`.
///
/// # Errors
///
/// Devolve [`IdReason::Empty`] para vazio, [`IdReason::TooLong`] acima de 64 bytes e
/// [`IdReason::InvalidChar`] para byte fora do alfabeto.
fn validate(value: &str) -> Result<(), IdReason> {
    auy_trace_result!(internal, "agent", "agent.tool.validate", {
        if value.is_empty() {
            return Err(IdReason::Empty);
        }
        if value.len() > MAX_TOOL_ID_LEN {
            return Err(IdReason::TooLong);
        }
        for byte in value.bytes() {
            if !(byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-')) {
                return Err(IdReason::InvalidChar);
            }
        }
        Ok(())
    })
}
