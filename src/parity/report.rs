//! Relatório de paridade: modo, resultado e o primeiro byte divergente.

use telemetry_auy::auy_trace;
/// Como a comparação foi feita.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ParityMode {
    /// Comparação byte a byte, automática.
    Bytes,
    /// Comparação de DOM normalizado, feita pelo consumidor.
    Dom,
}

/// Resultado observável.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ParityOutcome {
    /// Idêntico.
    Equal,
    /// Divergente.
    Different,
    /// Exige medição humana ou do consumidor.
    Manual,
}

/// Relatório de uma comparação.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct ParityReport {
    mode: ParityMode,
    outcome: ParityOutcome,
    expected_len: usize,
    actual_len: usize,
}

impl ParityReport {
    /// Compara bytes: o único modo automático.
    ///
    /// O resultado é `Equal` somente quando os slices são iguais; tamanhos diferentes produzem
    /// `Different`. Tamanhos são registrados para diagnóstico, não para julgamento de DOM.
    ///
    /// ```
    /// use commons_auy::parity::{ParityMode, ParityReport};
    ///
    /// let report = ParityReport::compare_bytes(b"<p>a</p>", b"<p>a</p>");
    /// assert_eq!(report.mode(), ParityMode::Bytes);
    /// assert!(report.is_equal());
    /// ```
    #[must_use]
    pub fn compare_bytes(expected: &[u8], actual: &[u8]) -> Self {
        auy_trace!(public, "parity", "parity.report.compare_bytes", {
            let outcome = if expected == actual {
                ParityOutcome::Equal
            } else {
                ParityOutcome::Different
            };
            Self {
                mode: ParityMode::Bytes,
                outcome,
                expected_len: expected.len(),
                actual_len: actual.len(),
            }
        })
    }

    /// Registra o veredito de DOM que o consumidor obteve.
    ///
    /// O consumidor decide; este construtor só preserva o resultado e o modo.
    #[must_use]
    pub const fn compare_dom(outcome: ParityOutcome) -> Self {
        Self {
            mode: ParityMode::Dom,
            outcome,
            expected_len: 0,
            actual_len: 0,
        }
    }

    /// Registra que a comparação exige uma pessoa.
    #[must_use]
    pub const fn manual() -> Self {
        Self {
            mode: ParityMode::Dom,
            outcome: ParityOutcome::Manual,
            expected_len: 0,
            actual_len: 0,
        }
    }

    /// Modo usado.
    #[must_use]
    pub const fn mode(self) -> ParityMode {
        self.mode
    }

    /// Resultado.
    #[must_use]
    pub const fn outcome(self) -> ParityOutcome {
        self.outcome
    }

    /// Tamanho esperado, em bytes.
    #[must_use]
    pub const fn expected_len(self) -> usize {
        self.expected_len
    }

    /// Tamanho obtido, em bytes.
    #[must_use]
    pub const fn actual_len(self) -> usize {
        self.actual_len
    }

    /// `true` somente quando o resultado é `Equal`.
    #[must_use]
    pub const fn is_equal(self) -> bool {
        matches!(self.outcome, ParityOutcome::Equal)
    }
}

/// Primeiro índice em que dois bytes diferem, ou `None` se são iguais.
///
/// Com um prefixo comum, devolve o índice do primeiro byte excedente.
#[must_use]
pub fn first_difference(expected: &[u8], actual: &[u8]) -> Option<usize> {
    auy_trace!(public, "parity", "parity.report.first_difference", {
        for (index, (left, right)) in expected.iter().zip(actual).enumerate() {
            if left != right {
                return Some(index);
            }
        }
        if expected.len() == actual.len() {
            None
        } else {
            Some(expected.len().min(actual.len()))
        }
    })
}

#[cfg(test)]
#[path = "report.test.rs"]
mod tests;
