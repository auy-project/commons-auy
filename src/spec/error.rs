//! Erro do contrato de tabela gerada.

use alloc::string::String;
use core::fmt;

/// Falha ao verificar uma tabela gerada.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// O insumo não corresponde ao hash declarado.
    DigestMismatch {
        /// Hash declarado, em hexadecimal.
        expected: String,
        /// Hash observado, em hexadecimal.
        actual: String,
    },
    /// O arquivo não começa pelo cabeçalho canônico.
    HeaderMismatch,
}

impl Error {
    /// Código estável no formato `dominio.fato`.
    #[must_use]
    pub const fn code(&self) -> &'static str {
        match self {
            Self::DigestMismatch { .. } => "spec.stale_table",
            Self::HeaderMismatch => "spec.header_mismatch",
        }
    }

    /// Saída de processo sugerida: `4`, conflito entre declarado e observado.
    #[must_use]
    pub const fn exit_code(&self) -> u8 {
        4
    }

    /// `true` somente quando repetir pode resolver.
    #[must_use]
    pub const fn retryable(&self) -> bool {
        false
    }

    /// Comando que reproduz a falha.
    #[must_use]
    pub const fn reproduce(&self) -> &'static str {
        "cargo test -p commons-auy"
    }

    /// Próximo passo, sem repetir valor sensível.
    #[must_use]
    pub const fn hint(&self) -> &'static str {
        match self {
            Self::DigestMismatch { .. } => "Rode o gerador e revise o diff da tabela.",
            Self::HeaderMismatch => "O arquivo é derivado: rode o gerador a partir do insumo.",
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::DigestMismatch { expected, actual } => {
                write!(
                    formatter,
                    "hash do insumo mudou: esperado {expected}, observado {actual}"
                )
            }
            Self::HeaderMismatch => formatter.write_str("cabeçalho de arquivo gerado ausente"),
        }
    }
}

impl core::error::Error for Error {}
