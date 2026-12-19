//! Erro do contrato de auditoria.

use core::fmt;

/// Falha ao nomear uma regra.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Nome fora de `[a-z][a-z0-9_]*` ou acima do limite.
    InvalidRuleId {
        /// Valor recusado.
        value: &'static str,
    },
}

impl Error {
    /// Código estável no formato `dominio.fato`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::InvalidRuleId { .. } => "audit.invalid_rule",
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
        "Use `[a-z][a-z0-9_]*`, com até 64 bytes."
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidRuleId { value } => {
                formatter.write_str("regra inválida `")?;
                formatter.write_str(value)?;
                formatter.write_str("`")
            }
        }
    }
}

impl core::error::Error for Error {}
