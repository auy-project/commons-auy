//! Erro do vocabulário de agente.

use core::fmt;

/// Por que um identificador foi recusado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdReason {
    /// Texto vazio.
    Empty,
    /// Acima do limite.
    TooLong,
    /// Byte fora do alfabeto declarado.
    InvalidChar,
}

impl fmt::Display for IdReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("vazio"),
            Self::TooLong => formatter.write_str("acima de 64 bytes"),
            Self::InvalidChar => formatter.write_str("caractere fora do alfabeto"),
        }
    }
}

/// Falha ao validar uma entrada do vocabulário de agente.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Id de confirmação inválido.
    InvalidConfirmationId(IdReason),
    /// Id de ferramenta inválido.
    InvalidToolId(IdReason),
}

impl Error {
    /// Código estável no formato `dominio.fato`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidConfirmationId(_) => "agent.invalid_confirmation_id",
            Self::InvalidToolId(_) => "agent.invalid_tool_id",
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
        "Confirmação aceita `[A-Za-z0-9._:-]`; ferramenta aceita `[A-Za-z0-9_-]`; até 64 bytes."
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidConfirmationId(reason) => {
                write!(formatter, "id de confirmação inválido: {reason}")
            }
            Self::InvalidToolId(reason) => write!(formatter, "id de ferramenta inválido: {reason}"),
        }
    }
}

impl core::error::Error for Error {}
