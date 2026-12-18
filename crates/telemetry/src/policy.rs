//! Política de campos e redação fail-closed.

use core::fmt;

use crate::auy_trace;
use crate::field::Field;
use crate::redacted::Redacted;

pub use crate::redacted::Redacted as RedactedValue;

/// Conjunto de campos que podem sair do crate.
#[derive(Clone, Copy, Debug)]
pub struct PolicyFields {
    allowed: &'static [Field],
}

impl PolicyFields {
    /// Allowlist canônica declarada no `MODULE.md`.
    #[must_use]
    pub const fn canonical() -> Self {
        Self {
            allowed: &Field::ALL,
        }
    }

    /// Subconjunto explícito da allowlist canônica.
    #[must_use]
    pub const fn new(allowed: &'static [Field]) -> Self {
        Self { allowed }
    }

    /// Um campo fora da allowlist nunca é emitido.
    #[must_use]
    pub fn allows_key(&self, key: &str) -> bool {
        auy_trace!(internal, "telemetry", "telemetry.policy.allows_key", {
            Field::from_key(key).is_some_and(|field| self.allowed.contains(&field))
        })
    }
}

impl Default for PolicyFields {
    fn default() -> Self {
        Self::canonical()
    }
}

/// Resultado de uma projeção autorizada.
#[derive(Clone, Copy)]
pub enum Projected<'a> {
    /// Valor fechado, seguro para projeção.
    Raw(&'a str),
    /// Valor que parecia sensível e foi redigido.
    Redacted(Redacted<&'a str>),
}

impl Projected<'_> {
    /// Texto seguro para projeção; valores redigidos viram marcador estático.
    #[must_use]
    pub const fn as_str(&self) -> &str {
        match self {
            Self::Raw(value) => value,
            Self::Redacted(_) => "<redacted:credential>",
        }
    }

    /// Se o valor foi redigido.
    #[must_use]
    pub const fn is_redacted(&self) -> bool {
        matches!(self, Self::Redacted(_))
    }
}

impl fmt::Display for Projected<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Raw(value) => formatter.write_str(value),
            Self::Redacted(value) => value.fmt(formatter),
        }
    }
}

impl fmt::Debug for Projected<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

/// Aplica a allowlist e redige valores com aparência de segredo.
#[derive(Clone, Copy, Debug)]
pub struct RedactionPolicy {
    fields: PolicyFields,
}

impl RedactionPolicy {
    /// Política construída sobre um conjunto explícito de campos.
    #[must_use]
    pub const fn new(fields: PolicyFields) -> Self {
        Self { fields }
    }

    /// Projeta um campo apenas se ele passar na allowlist e na redação.
    #[must_use]
    pub fn project<'a>(&self, key: &str, value: &'a str) -> Option<Projected<'a>> {
        auy_trace!(internal, "telemetry", "telemetry.policy.project", {
            if !self.fields.allows_key(key) {
                return None;
            }
            if looks_sensitive(value) {
                Some(Projected::Redacted(Redacted::new(value, "credential")))
            } else {
                Some(Projected::Raw(value))
            }
        })
    }
}

impl Default for RedactionPolicy {
    fn default() -> Self {
        Self::new(PolicyFields::canonical())
    }
}

/// Heurística determinística de valor sensível: e-mail, URL ou documento longo.
fn looks_sensitive(value: &str) -> bool {
    auy_trace!(internal, "telemetry", "telemetry.policy.looks_sensitive", {
        if value.contains('@') || value.contains("://") {
            return true;
        }
        let mut run = 0_usize;
        for byte in value.bytes() {
            run = if byte.is_ascii_digit() {
                run.saturating_add(1)
            } else {
                0
            };
            if run >= 11 {
                return true;
            }
        }
        false
    })
}

#[cfg(test)]
#[path = "policy.test.rs"]
mod tests;
