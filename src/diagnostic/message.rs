//! Mensagem do envelope: uma linha curta, já redigida pelo produtor.

use alloc::borrow::Cow;
use core::fmt;

use crate::diagnostic::error::Error;
use crate::diagnostic::text;
use telemetry_auy::auy_trace_result;

/// Tamanho máximo de uma mensagem, em bytes.
pub(super) const MAX_MESSAGE_LEN: usize = 512;

/// Mensagem validada: não vazia, de uma linha e até `MAX_MESSAGE_LEN`.
///
/// A mensagem chega redigida. O tipo impede quebra de linha e tamanho abusivo; não
/// inspeciona se o conteúdo é sensível.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Message(Cow<'static, str>);

impl Message {
    /// Valida uma mensagem.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidMessage`] quando vazia, multilinha ou acima do limite.
    pub fn try_new(value: impl Into<Cow<'static, str>>) -> Result<Self, Error> {
        auy_trace_result!(public, "diagnostic", "diagnostic.message.try_new", {
            let value = value.into();
            match text::validate(&value, MAX_MESSAGE_LEN) {
                Ok(()) => Ok(Self(value)),
                Err(reason) => Err(Error::InvalidMessage(reason)),
            }
        })
    }

    /// A mensagem como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl fmt::Display for Message {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}
