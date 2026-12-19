//! Superfície de política de telemetria entregue pelo composition root.
//!
//! `Telemetry` não instala subscriber, não lê ambiente e não abre socket: apenas concentra a
//! allowlist, a regra de redação e, opcionalmente, a chave de pseudonimização.
use crate::auy_trace;
use crate::telemetry::policy::{PolicyFields, Projected, RedactionPolicy};
use crate::telemetry::pseudonym::{Pseudonym, PseudonymKey};

/// Política concentrada do composition root: allowlist, redação e pseudônimo opcional.
#[derive(Clone)]
pub struct Telemetry {
    fields: PolicyFields,
    redaction: RedactionPolicy,
    pseudonym: Option<PseudonymKey>,
}

impl Telemetry {
    /// Política sem pseudonimização.
    #[must_use]
    pub const fn new(fields: PolicyFields, redaction: RedactionPolicy) -> Self {
        Self {
            fields,
            redaction,
            pseudonym: None,
        }
    }

    /// Acrescenta a chave secreta de correlação.
    #[must_use]
    pub fn with_pseudonym(mut self, key: PseudonymKey) -> Self {
        self.pseudonym = Some(key);
        self
    }

    /// Allowlist em vigor.
    #[must_use]
    pub const fn fields(&self) -> PolicyFields {
        self.fields
    }

    /// Regra de redação em vigor.
    #[must_use]
    pub const fn redaction(&self) -> RedactionPolicy {
        self.redaction
    }

    /// Projeta um campo, ou o descarta quando a política nega.
    #[must_use]
    pub fn project<'a>(&self, key: &str, value: &'a str) -> Option<Projected<'a>> {
        auy_trace!(internal, "telemetry", "telemetry.telemetry.project", {
            self.redaction.project(key, value)
        })
    }

    /// Correlaciona um valor sem enviá-lo cru, quando há chave instalada.
    #[must_use]
    pub fn pseudonymize(&self, value: &str) -> Option<Pseudonym> {
        auy_trace!(internal, "telemetry", "telemetry.telemetry.pseudonymize", {
            self.pseudonym
                .as_ref()
                .map(|key| Pseudonym::new(key, value))
        })
    }
}

impl Default for Telemetry {
    fn default() -> Self {
        Self::new(PolicyFields::default(), RedactionPolicy::default())
    }
}
