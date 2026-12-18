//! Severidade e retentativa: o menor conjunto que o envelope distingue.

use core::fmt;

/// Gravidade de um diagnóstico.
///
/// A ordem declarada é a ordem canônica: `Error` antes de `Warning`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// Interrompe a operação.
    Error,
    /// Degradação; o modo estrito pode promovê-la a erro.
    Warning,
}

impl fmt::Display for Severity {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Error => formatter.write_str("error"),
            Self::Warning => formatter.write_str("warning"),
        }
    }
}

/// Se repetir a operação pode funcionar.
///
/// `Timeout` é a única condição retentável: contrato inválido não melhora repetindo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Retryability {
    /// Repetir não resolve.
    No,
    /// Estourou tempo; repetir pode resolver.
    Timeout,
}

impl Retryability {
    /// `true` somente para timeout.
    #[must_use]
    pub const fn is_retryable(self) -> bool {
        matches!(self, Self::Timeout)
    }
}
