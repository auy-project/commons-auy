//! Achado e relatório: a ordem canônica é uma função do conjunto, não da inserção.

use alloc::vec::Vec;

use crate::audit::rule::RuleId;
use telemetry_auy::auy_trace;

/// Gravidade de um achado.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Severity {
    /// Viola o contrato.
    Error,
    /// Degradação; o modo estrito promove a erro.
    Warning,
}

/// Um achado de auditoria.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Finding {
    rule: RuleId,
    offset: usize,
    severity: Severity,
}

impl Finding {
    /// Declara um achado.
    #[must_use]
    pub const fn new(rule: RuleId, offset: usize, severity: Severity) -> Self {
        Self {
            rule,
            offset,
            severity,
        }
    }

    /// Regra violada.
    #[must_use]
    pub const fn rule(self) -> RuleId {
        self.rule
    }

    /// Posição no fonte, em bytes ou linha, conforme o dono da regra.
    #[must_use]
    pub const fn offset(self) -> usize {
        self.offset
    }

    /// Gravidade.
    #[must_use]
    pub const fn severity(self) -> Severity {
        self.severity
    }
}

/// Conjunto de achados, ordenado na leitura.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    findings: Vec<Finding>,
}

impl Report {
    /// Relatório vazio.
    #[must_use]
    pub const fn new() -> Self {
        Self {
            findings: Vec::new(),
        }
    }

    /// Acrescenta um achado sem reordenar o armazenamento.
    ///
    /// A ordem canônica é produzida por [`Report::ordered`]; [`Report::as_slice`] devolve a ordem
    /// de inserção. Use `ordered` antes de serializar ou comparar relatórios.
    ///
    /// ```
    /// use commons_auy::audit::{Finding, Report, RuleId, Severity};
    ///
    /// let mut report = Report::new();
    /// report.push(Finding::new(RuleId::try_new("asset_missing")?, 0, Severity::Error));
    /// assert_eq!(report.len(), 1);
    /// # Ok::<(), commons_auy::audit::Error>(())
    /// ```
    pub fn push(&mut self, finding: Finding) {
        auy_trace!(public, "audit", "audit.report.push", {
            self.findings.push(finding);
        });
    }

    /// Achados na ordem canônica: posição, depois a ordem declarada das regras.
    ///
    /// Regra ausente de `order` vem depois de todas as declaradas. Empates preservam a
    /// inserção (ordenação estável).
    #[must_use]
    pub fn ordered(&self, order: &[RuleId]) -> Vec<Finding> {
        auy_trace!(public, "audit", "audit.report.ordered", {
            let mut sorted = self.findings.clone();
            sorted.sort_by_key(|finding| (finding.offset, rank(finding.rule, order)));
            sorted
        })
    }

    /// Achados como inseridos.
    #[must_use]
    pub fn as_slice(&self) -> &[Finding] {
        &self.findings
    }

    /// Quantidade de achados.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.findings.len()
    }

    /// Não há achados.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.findings.is_empty()
    }
}

fn rank(rule: RuleId, order: &[RuleId]) -> usize {
    auy_trace!(internal, "audit", "audit.report.rank", {
        order
            .iter()
            .position(|known| *known == rule)
            .unwrap_or(order.len())
    })
}

#[cfg(test)]
#[path = "report.test.rs"]
mod tests;
