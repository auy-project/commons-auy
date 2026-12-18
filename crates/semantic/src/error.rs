//! Erro do contrato semântico.

use core::fmt;

/// Campo do nó que falhou.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Field {
    /// Token canônico.
    Id,
    /// Nome legível.
    Name,
    /// Idioma.
    Lang,
    /// Texto de uma alternativa.
    AlternativeText,
}

impl Field {
    /// Nome estável do campo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Id => "id",
            Self::Name => "name",
            Self::Lang => "lang",
            Self::AlternativeText => "alternative.text",
        }
    }
}

impl fmt::Display for Field {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Por que um texto do nó foi recusado.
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
    /// Byte de controle.
    Control,
    /// Caractere fora do alfabeto do campo.
    InvalidChar,
}

impl fmt::Display for TextReason {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Empty => formatter.write_str("vazio"),
            Self::TooLong { len, max } => write!(formatter, "{len} bytes; o limite é {max}"),
            Self::Control => formatter.write_str("contém byte de controle"),
            Self::InvalidChar => formatter.write_str("caractere fora do alfabeto"),
        }
    }
}

/// Falha ao construir um nó.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Campo inválido.
    InvalidField {
        /// Campo recusado.
        field: Field,
        /// Motivo.
        reason: TextReason,
    },
    /// Natureza `media` sem nenhuma alternativa.
    MissingAlternative,
}

impl Error {
    /// Código estável no formato `dominio.fato`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidField { .. } => "semantic.contract",
            Self::MissingAlternative => "semantic.missing_alternative",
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
        "cargo test -p semantic-auy"
    }

    /// Próximo passo, sem repetir valor sensível.
    #[must_use]
    pub const fn hint(self) -> &'static str {
        match self {
            Self::InvalidField { .. } => {
                "Use id minúsculo, nome curto, BCP 47 e alternativa de uma linha."
            }
            Self::MissingAlternative => "Mídia exige ao menos uma alternativa com texto e idioma.",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidField { field, reason } => {
                write!(formatter, "campo `{field}` inválido: {reason}")
            }
            Self::MissingAlternative => formatter.write_str("mídia sem alternativa"),
        }
    }
}

impl core::error::Error for Error {}
