//! Comando de reprodução: o que o chamador executa para ver a falha de novo.

use core::fmt;

use crate::diagnostic::error::Error;
use crate::diagnostic::text;
use telemetry_auy::auy_trace_result;

/// Tamanho máximo de um comando de reprodução, em bytes.
pub(super) const MAX_REPRODUCE_LEN: usize = 256;

/// Comando de reprodução validado: não vazio, de uma linha.
///
/// O tipo não executa nem resolve o comando; quem o declara garante que ele existe no
/// ambiente do módulo (gate `commands.live`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Reproduce(&'static str);

impl Reproduce {
    /// Valida um comando estático.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidReproduce`] quando vazio, multilinha ou acima do limite.
    pub fn try_new(value: &'static str) -> Result<Self, Error> {
        auy_trace_result!(public, "diagnostic", "diagnostic.reproduce.try_new", {
            match text::validate(value, MAX_REPRODUCE_LEN) {
                Ok(()) => Ok(Self(value)),
                Err(reason) => Err(Error::InvalidReproduce(reason)),
            }
        })
    }

    /// O comando como texto.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for Reproduce {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}
