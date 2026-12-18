//! Erro do contrato de diagnóstico: o modelo de erro AUY aplicado ao envelope.

use core::fmt;

/// Por que um código foi recusado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum CodeReason {
    /// Texto vazio.
    Empty,
    /// Acima do tamanho máximo.
    TooLong,
    /// Segmento vazio: ponto no início, no fim ou duplicado.
    EmptySegment,
    /// Byte fora de `[a-z0-9_.]`, ou segmento que não começa por letra.
    InvalidChar,
}

impl fmt::Display for CodeReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("vazio"),
            Self::TooLong => formatter.write_str("acima do limite de 64 bytes"),
            Self::EmptySegment => formatter.write_str("segmento vazio"),
            Self::InvalidChar => formatter.write_str("use `[a-z0-9_.]`, começando por letra"),
        }
    }
}

/// Por que um texto de uma linha foi recusado.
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

/// Falha ao validar uma entrada do envelope.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Código fora do formato `dominio.fato`.
    InvalidCode {
        /// Código recusado.
        value: &'static str,
        /// Motivo da recusa.
        reason: CodeReason,
    },
    /// Dica vazia, multilinha ou acima do limite.
    InvalidHint(TextReason),
    /// Reprodução vazia, multilinha ou acima do limite.
    InvalidReproduce(TextReason),
    /// Mensagem vazia, multilinha ou acima do limite.
    InvalidMessage(TextReason),
}

impl Error {
    /// Código estável no formato `dominio.fato`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidCode { .. } => "diagnostic.invalid_code",
            Self::InvalidHint(_) => "diagnostic.invalid_hint",
            Self::InvalidReproduce(_) => "diagnostic.invalid_reproduce",
            Self::InvalidMessage(_) => "diagnostic.invalid_message",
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
        "cargo test -p diagnostic-auy"
    }

    /// Próximo passo, sem repetir valor sensível.
    #[must_use]
    pub const fn hint(self) -> &'static str {
        match self {
            Self::InvalidCode { .. } => {
                "Use `dominio.fato` em minúsculas, com segmentos não vazios."
            }
            Self::InvalidHint(_) => "Dica é uma linha curta e acionável.",
            Self::InvalidReproduce(_) => "Reprodução é um comando existente, em uma linha.",
            Self::InvalidMessage(_) => "Mensagem é uma linha curta, sem dado sensível.",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidCode { value, reason } => {
                formatter.write_str("código inválido `")?;
                formatter.write_str(value)?;
                formatter.write_str("`: ")?;
                reason.fmt(formatter)
            }
            Self::InvalidHint(reason) => write!(formatter, "dica inválida: {reason}"),
            Self::InvalidReproduce(reason) => write!(formatter, "reprodução inválida: {reason}"),
            Self::InvalidMessage(reason) => write!(formatter, "mensagem inválida: {reason}"),
        }
    }
}

impl core::error::Error for Error {}
