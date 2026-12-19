//! Dica de correção: texto curto, de uma linha, sem eco de valor sensível.

use core::fmt;

use crate::diagnostic::error::Error;
use crate::diagnostic::text;
use telemetry_auy::auy_trace_result;

/// Tamanho máximo de uma dica, em bytes.
pub(super) const MAX_HINT_LEN: usize = 256;

/// Dica de próximo passo, validada.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Hint(&'static str);

impl Hint {
    /// Valida uma dica estática.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidHint`] quando vazia, multilinha ou acima do limite.
    pub fn try_new(value: &'static str) -> Result<Self, Error> {
        auy_trace_result!(public, "diagnostic", "diagnostic.hint.try_new", {
            match text::validate(value, MAX_HINT_LEN) {
                Ok(()) => Ok(Self(value)),
                Err(reason) => Err(Error::InvalidHint(reason)),
            }
        })
    }

    /// A dica como texto.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for Hint {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}
