//! Política de telemetria e redação: contratos do namespace `telemetry`.
//!
//! **O que garante:** campos permitidos, instrumentação por função com `elapsed_ns` e A/B,
//! pseudonimização e redação fail-closed, sem subscriber instalado por biblioteca.
//!
//! **O que não garante:** que um exporter receba os eventos, que o Collector exista, nem que
//! a política escolhida pelo composition root cubra o domínio do chamador.
//!
//! ```
//! let value = commons_auy::auy_trace!(public, "demo", "demo.compute", { 1 + 1 });
//! assert_eq!(value, 2);
//! ```

/// Costura de relógio e implementação padrão (`StdClock`).
mod clock;
/// Allowlist fechada de campos de telemetria.
mod field;
/// Política de campos e redação fail-closed.
mod policy;
/// HMAC-SHA256 para correlação sem PII.
mod pseudonym;
/// Valor sensível que nunca se revela em `Debug`/`Display`.
mod redacted;
/// Superfície de política entregue pelo composition root.
mod surface;

pub use clock::{Clock, StdClock, now_ns, set_clock};
pub use field::Field;
pub use policy::{PolicyFields, Projected, RedactionPolicy};
pub use pseudonym::Error as PseudonymError;
pub use pseudonym::{Pseudonym, PseudonymKey};
pub use redacted::Redacted;
pub use surface::Telemetry;

#[cfg(test)]
#[path = "boundary.test.rs"]
mod boundary_test;

#[cfg(test)]
mod test;
