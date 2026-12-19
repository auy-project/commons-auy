//! Erro do registro de política.

use core::fmt;

/// Por que um texto do registro foi recusado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TextReason {
    /// Texto vazio.
    Empty,
    /// Acima do limite do campo.
    TooLong {
        /// Bytes recebidos.
        len: usize,
        /// Limite do campo.
        max: usize,
    },
    /// Byte de controle: quebra de linha, tabulação ou `DEL`.
    Control,
}

impl fmt::Display for TextReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("vazio"),
            Self::TooLong { len, max } => write!(formatter, "{len} bytes; o limite é {max}"),
            Self::Control => formatter.write_str("contém byte de controle"),
        }
    }
}

/// Falha ao declarar uma política.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Dono vazio, multilinha ou acima do limite.
    InvalidOwner(TextReason),
    /// Versão de allowlist inválida.
    InvalidVersion(TextReason),
    /// Gatilho de reavaliação inválido.
    InvalidTrigger(TextReason),
}

impl Error {
    /// Código estável no formato `dominio.fato`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidOwner(_) => "trust.invalid_owner",
            Self::InvalidVersion(_) => "trust.invalid_version",
            Self::InvalidTrigger(_) => "trust.invalid_trigger",
        }
    }

    /// Saída de processo sugerida: `2`, entrada inválida.
    #[must_use]
    pub const fn exit_code(self) -> u8 {
        2
    }

    /// `true` somente quando repetir pode resolver.
    #[must_use]
    pub const fn retryable(self) -> bool {
        false
    }

    /// Comando que reproduz a falha.
    #[must_use]
    pub const fn reproduce(self) -> &'static str {
        "cargo test -p commons-auy"
    }

    /// Próximo passo, sem repetir valor sensível.
    #[must_use]
    pub const fn hint(self) -> &'static str {
        "Declare dono, versão e gatilho como texto curto de uma linha."
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOwner(reason) => write!(formatter, "dono inválido: {reason}"),
            Self::InvalidVersion(reason) => write!(formatter, "versão inválida: {reason}"),
            Self::InvalidTrigger(reason) => write!(formatter, "gatilho inválido: {reason}"),
        }
    }
}

impl core::error::Error for Error {}
