//! Wrapper que nunca revela o valor que carrega.

use core::fmt;
use core::marker::PhantomData;

/// Valor sensível que só pode ser lido por quem chama `into_inner`.
///
/// `Debug` e `Display` são manuais: nenhum dos dois pode escrever o valor protegido.
#[derive(Clone, Copy)]
pub struct Redacted<T> {
    value: T,
    reason: &'static str,
    marker: PhantomData<fn() -> T>,
}

impl<T> Redacted<T> {
    /// Protege um valor com o motivo da redação.
    #[must_use]
    pub const fn new(value: T, reason: &'static str) -> Self {
        Self {
            value,
            reason,
            marker: PhantomData,
        }
    }

    /// Motivo estável da redação.
    #[must_use]
    pub const fn reason(&self) -> &'static str {
        self.reason
    }

    /// Devolve o valor a quem tem autoridade para usá-lo.
    #[must_use]
    pub fn into_inner(self) -> T {
        self.value
    }
}

impl<T> fmt::Debug for Redacted<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "<redacted:{}>", self.reason)
    }
}

impl<T> fmt::Display for Redacted<T> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "<redacted:{}>", self.reason)
    }
}
