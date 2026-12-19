//! Nome de regra: identificador estável do conjunto fechado de um crate.

use core::fmt;

use crate::audit::error::Error;
use telemetry_auy::auy_trace_result;

/// Tamanho máximo de um nome de regra, em bytes.
pub(super) const MAX_RULE_ID_LEN: usize = 64;

/// Nome de regra validado: `[a-z][a-z0-9_]*`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct RuleId(&'static str);

impl RuleId {
    /// Valida um nome de regra.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidRuleId`] para vazio, acima do limite ou fora do alfabeto.
    pub fn try_new(value: &'static str) -> Result<Self, Error> {
        auy_trace_result!(public, "audit", "audit.rule.try_new", {
            if value.is_empty()
                || value.len() > MAX_RULE_ID_LEN
                || !value.starts_with(|first: char| first.is_ascii_lowercase())
                || !value.chars().all(|character| {
                    character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
                })
            {
                return Err(Error::InvalidRuleId { value });
            }
            Ok(Self(value))
        })
    }

    /// O nome como texto.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for RuleId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

#[cfg(test)]
#[path = "rule.test.rs"]
mod tests;
