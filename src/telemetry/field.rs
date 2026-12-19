//! Allowlist fechada de campos de telemetria AUY.
//!
//! Um campo só existe se estiver nesta lista; qualquer outro é negado antes da primeira
//! projeção. A lista é declarada no `MODULE.md` do módulo `telemetry` e aqui tem sua forma
//! executável.

use crate::auy_trace;

/// Campo permitido em span, evento, log e métrica derivada.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Field {
    /// Fase do par instrumentado (`enter`/`exit`).
    Phase,
    /// Nome estável `modulo.operacao`.
    Op,
    /// Desfecho da operação (`ok`/`err`).
    Outcome,
    /// Dimensão A/B declarada no `MODULE.md`.
    Variant,
    /// Tempo decorrido em nanossegundos.
    ElapsedNs,
    /// Tipo fechado de erro.
    ErrorType,
    /// Idioma do valor localizado.
    Lang,
    /// Estado derivado de `SemanticNode`.
    Status,
}

impl Field {
    /// Todos os campos, na ordem canônica.
    pub const ALL: [Self; 8] = [
        Self::Phase,
        Self::Op,
        Self::Outcome,
        Self::Variant,
        Self::ElapsedNs,
        Self::ErrorType,
        Self::Lang,
        Self::Status,
    ];

    /// Token estável do campo.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Phase => "phase",
            Self::Op => "op",
            Self::Outcome => "outcome",
            Self::Variant => "variant",
            Self::ElapsedNs => "elapsed_ns",
            Self::ErrorType => "error.type",
            Self::Lang => "lang",
            Self::Status => "status",
        }
    }

    /// Campo correspondente a um token, se o token for conhecido.
    #[must_use]
    pub fn from_key(key: &str) -> Option<Self> {
        auy_trace!(internal, "telemetry", "telemetry.field.from_key", {
            Self::ALL.into_iter().find(|field| field.as_str() == key)
        })
    }
}

#[cfg(test)]
#[path = "field.test.rs"]
mod tests;
