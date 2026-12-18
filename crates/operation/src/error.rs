//! Erro do contrato de operação.

use alloc::string::String;
use core::fmt;

/// Por que um id foi recusado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum IdReason {
    /// Texto vazio.
    Empty,
    /// Acima do limite.
    TooLong,
    /// Ponto no início, no fim ou duplicado.
    EmptySegment,
    /// Byte fora de `[a-z0-9_]`, ou segmento que não começa por letra.
    InvalidChar,
    /// Menos de dois segmentos: falta o módulo ou a operação.
    NotQualified,
}

impl fmt::Display for IdReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("vazio"),
            Self::TooLong => formatter.write_str("acima do limite de 128 bytes"),
            Self::EmptySegment => formatter.write_str("segmento vazio"),
            Self::InvalidChar => formatter.write_str("use `[a-z0-9_]`, começando por letra"),
            Self::NotQualified => formatter.write_str("use `module.operation`"),
        }
    }
}

/// Falha ao validar um id de operação ou módulo.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Id de operação inválido.
    InvalidOperationId {
        /// Valor recusado.
        value: String,
        /// Motivo.
        reason: IdReason,
    },
    /// Nome de módulo inválido.
    InvalidModuleName {
        /// Valor recusado.
        value: String,
        /// Motivo.
        reason: IdReason,
    },
}

impl Error {
    /// Código estável no formato `dominio.fato`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::InvalidOperationId { .. } => "operation.invalid_id",
            Self::InvalidModuleName { .. } => "operation.invalid_module",
        }
    }

    /// Saída de processo sugerida: `2`, entrada inválida.
    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        2
    }

    /// `true` somente quando repetir pode resolver.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        false
    }

    /// Comando que reproduz a falha.
    #[must_use]
    pub const fn reproduce(&self) -> &'static str {
        "cargo test -p operation-auy"
    }

    /// Próximo passo, sem repetir valor sensível.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        "Use segmentos minúsculos `[a-z0-9_]` separados por ponto."
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidOperationId { value, reason } => {
                formatter.write_str("id de operação inválido `")?;
                formatter.write_str(value)?;
                formatter.write_str("`: ")?;
                reason.fmt(formatter)
            }
            Self::InvalidModuleName { value, reason } => {
                formatter.write_str("nome de módulo inválido `")?;
                formatter.write_str(value)?;
                formatter.write_str("`: ")?;
                reason.fmt(formatter)
            }
        }
    }
}

impl core::error::Error for Error {}
