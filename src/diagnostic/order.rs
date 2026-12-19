//! Lista canônica: a ordem é invariante do tipo, não do chamador.

use alloc::vec::Vec;

use crate::diagnostic::envelope::Diagnostic;
use telemetry_auy::auy_trace;

/// Diagnósticos sempre na ordem canônica.
///
/// `push` insere na posição ordenada; a ordem de entrada é irrelevante. Diagnósticos
/// iguais ficam adjacentes e são indistinguíveis na saída, porque todos os campos são iguais.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DiagnosticList(Vec<Diagnostic>);

impl DiagnosticList {
    /// Lista vazia.
    #[must_use]
    pub const fn new() -> Self {
        Self(Vec::new())
    }

    /// Insere na posição que mantém a ordem canônica.
    ///
    /// A chave é [`Diagnostic`]: severidade, código, mensagem, reprodução, dica e retentativa,
    /// nessa ordem. Duplicados exatos ficam adjacentes. A inserção é `O(n)` por causa do
    /// deslocamento do vetor; a leitura já sai ordenada, sem custo de classificação.
    pub fn push(&mut self, diagnostic: Diagnostic) {
        auy_trace!(public, "diagnostic", "diagnostic.list.push", {
            let index = match self.0.binary_search(&diagnostic) {
                Ok(index) | Err(index) => index,
            };
            self.0.insert(index, diagnostic);
        });
    }

    /// Elementos na ordem canônica.
    #[must_use]
    pub fn as_slice(&self) -> &[Diagnostic] {
        &self.0
    }

    /// Quantidade de elementos.
    #[must_use]
    pub const fn len(&self) -> usize {
        self.0.len()
    }

    /// Não há elementos.
    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// Itera na ordem canônica, emprestando os elementos.
    ///
    /// Como [`DiagnosticList::push`] já insere na posição correta, não há operação de leitura que
    /// devolva uma ordem diferente. Para contar sem alocar, use [`DiagnosticList::len`].
    pub fn iter(&self) -> impl Iterator<Item = &Diagnostic> {
        self.0.iter()
    }
}

#[cfg(test)]
#[path = "order.test.rs"]
mod tests;
