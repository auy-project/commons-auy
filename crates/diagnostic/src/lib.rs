//! Diagnóstico canônico: o envelope de erro compartilhado entre as libs AUY.
//!
//! **O que garante:**
//!
//! - `Code`, `Hint`, `Reproduce` e `Message` são tipos validados: nenhum `&str` arbitrário
//!   atravessa a fronteira do envelope.
//! - `DiagnosticList` mantém a ordem canônica por construção (severidade, código, mensagem,
//!   reprodução, dica, retentativa), sem depender da ordem de entrada.
//! - `Error` segue o modelo de erro AUY: código estável, saída de processo, retentativa só em
//!   timeout, comando de reprodução e dica.
//!
//! **O que não garante:** que o comando de reprodução exista no ambiente do chamador, que a
//! mensagem baste para o domínio de quem errou, nem que um valor já redigido continue seguro
//! em outro destino. O envelope transporta texto; a redação é do produtor.
//!
//! ```
//! use diagnostic_auy::{Code, Diagnostic, DiagnosticInput, Message, Reproduce,
//!     Retryability, Severity};
//!
//! let envelope = Diagnostic::from_input(DiagnosticInput {
//!     code: Code::try_new("asset.missing")?,
//!     message: Message::try_new("Chave de asset ausente no manifesto.")?,
//!     reproduce: Reproduce::try_new("cargo test -p diagnostic-auy")?,
//!     hint: None,
//!     severity: Severity::Error,
//!     retryable: Retryability::No,
//! });
//! assert_eq!(envelope.code().as_str(), "asset.missing");
//! # Ok::<(), diagnostic_auy::Error>(())
//! ```

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

#[cfg(feature = "diag-macro")]
mod compile_error;

pub mod code;
pub mod diagnostic;
pub mod error;
pub mod hint;
pub mod message;
pub mod order;
pub mod reproduce;
pub mod severity;
pub(crate) mod text;

pub use code::Code;
pub use diagnostic::{Diagnostic, DiagnosticInput};
pub use error::{CodeReason, Error, TextReason};
pub use hint::Hint;
pub use message::Message;
pub use order::DiagnosticList;
pub use reproduce::Reproduce;
pub use severity::{Retryability, Severity};
