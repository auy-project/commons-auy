//! Envelope de diagnóstico: partes validadas e ordem canônica.

use crate::diagnostic::code::Code;
use crate::diagnostic::hint::Hint;
use crate::diagnostic::message::Message;
use crate::diagnostic::reproduce::Reproduce;
use crate::diagnostic::severity::{Retryability, Severity};
use telemetry_auy::auy_trace;

/// Entrada do envelope, com as partes já validadas.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DiagnosticInput {
    /// Código estável no formato `dominio.fato`.
    pub code: Code,
    /// Mensagem já redigida.
    pub message: Message,
    /// Comando que reproduz a falha.
    pub reproduce: Reproduce,
    /// Próximo passo, quando existe.
    pub hint: Option<Hint>,
    /// Gravidade.
    pub severity: Severity,
    /// Se repetir pode resolver.
    pub retryable: Retryability,
}

/// Um diagnóstico pronto para transporte.
///
/// A ordem dos campos é a ordem canônica da lista: severidade, código, mensagem, reprodução,
/// dica e retentativa. `Ord` é derivado dessa declaração; mudá-la muda o golden da ordem.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Diagnostic {
    severity: Severity,
    code: Code,
    message: Message,
    reproduce: Reproduce,
    hint: Option<Hint>,
    retryable: Retryability,
}

impl Diagnostic {
    /// Monta o envelope a partir de partes já validadas; não revalida nem executa o comando.
    ///
    /// A ordem dos campos na entrada é irrelevante: a representação resultante segue a ordem
    /// canônica usada por [`DiagnosticList`](crate::diagnostic::DiagnosticList).
    ///
    /// ```
    /// use commons_auy::diagnostic::{
    ///     Code, Diagnostic, DiagnosticInput, Message, Reproduce, Retryability, Severity,
    /// };
    ///
    /// let diagnostic = Diagnostic::from_input(DiagnosticInput {
    ///     code: Code::try_new("asset.missing")?,
    ///     message: Message::try_new("Chave ausente.")?,
    ///     reproduce: Reproduce::try_new("cargo test -p commons-auy")?,
    ///     hint: None,
    ///     severity: Severity::Error,
    ///     retryable: Retryability::No,
    /// });
    /// assert_eq!(diagnostic.code().as_str(), "asset.missing");
    /// # Ok::<(), commons_auy::diagnostic::Error>(())
    /// ```
    #[must_use]
    pub fn from_input(input: DiagnosticInput) -> Self {
        auy_trace!(public, "diagnostic", "diagnostic.envelope.from_input", {
            let DiagnosticInput {
                code,
                message,
                reproduce,
                hint,
                severity,
                retryable,
            } = input;
            Self {
                severity,
                code,
                message,
                reproduce,
                hint,
                retryable,
            }
        })
    }

    /// Código estável.
    #[must_use]
    pub const fn code(&self) -> Code {
        self.code
    }

    /// Mensagem redigida.
    #[must_use]
    pub const fn message(&self) -> &Message {
        &self.message
    }

    /// Comando que reproduz a falha.
    #[must_use]
    pub const fn reproduce(&self) -> Reproduce {
        self.reproduce
    }

    /// Próximo passo, quando existe.
    #[must_use]
    pub const fn hint(&self) -> Option<Hint> {
        self.hint
    }

    /// Gravidade.
    #[must_use]
    pub const fn severity(&self) -> Severity {
        self.severity
    }

    /// Se repetir pode resolver.
    #[must_use]
    pub const fn retryable(&self) -> Retryability {
        self.retryable
    }
}
