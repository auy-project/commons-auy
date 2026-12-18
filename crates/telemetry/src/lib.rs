//! Instrumentação por função das libs AUY.
//!
//! As macros criam um span `DEBUG` com `name = op` e emitem um par
//! `phase=enter`/`phase=exit` com `elapsed_ns`, `outcome` e `variant`. Os targets são apenas
//! `auy-<módulo>` (público) e `auy-<módulo>.internal` (interno). Sem subscriber que aceite
//! DEBUG, nada é medido, alocado ou emitido.
//!
//! ```
//! let value = telemetry_auy::auy_trace!(public, "demo", "demo.compute", { 1 + 1 });
//! assert_eq!(value, 2);
//! ```

/// Costura de relógio e implementação padrão (`StdClock`).
pub mod clock;
/// Allowlist fechada de campos de telemetria.
pub mod field;
/// Política de campos e redação fail-closed.
pub mod policy;
/// HMAC-SHA256 para correlação sem PII.
pub mod pseudonym;
/// Valor sensível que nunca se revela em `Debug`/`Display`.
pub mod redacted;
/// Superfície de política entregue pelo composition root.
pub mod telemetry;

pub use field::Field;
pub use policy::{PolicyFields, Projected, RedactionPolicy};
pub use pseudonym::Error as PseudonymError;
pub use pseudonym::{Pseudonym, PseudonymKey};
pub use telemetry::Telemetry;

pub use clock::{Clock, StdClock, now_ns, set_clock};

#[cfg(test)]
#[path = "boundary.test.rs"]
mod boundary_test;

#[cfg(test)]
mod test;

#[doc(hidden)]
pub use tracing::{Level as __Level, enabled as __enabled, event as __event, span as __span};

#[doc(hidden)]
#[macro_export]
macro_rules! __auy_call {
    ($target:expr, $op:literal, $variant:literal, $body:block) => {{
        if $crate::__enabled!(target: $target, $crate::__Level::DEBUG) {
            let __start = $crate::now_ns();
            let __span = $crate::__span!(
                target: $target,
                $crate::__Level::DEBUG,
                $op,
                variant = $variant
            );
            let __guard = __span.enter();
            $crate::__event!(
                target: $target,
                parent: &__span,
                $crate::__Level::DEBUG,
                phase = "enter",
                op = $op,
                variant = $variant,
                "auy_trace"
            );
            let __result = $body;
            let __elapsed_ns = $crate::now_ns().saturating_sub(__start);
            drop(__guard);
            $crate::__event!(
                target: $target,
                parent: &__span,
                $crate::__Level::DEBUG,
                phase = "exit",
                op = $op,
                variant = $variant,
                elapsed_ns = __elapsed_ns,
                outcome = "ok",
                "auy_trace"
            );
            __result
        } else {
            $body
        }
    }};
}

#[doc(hidden)]
#[macro_export]
macro_rules! __auy_result {
    ($target:expr, $op:literal, $variant:literal, $body:block) => {{
        if $crate::__enabled!(target: $target, $crate::__Level::DEBUG) {
            let __start = $crate::now_ns();
            let __span = $crate::__span!(
                target: $target,
                $crate::__Level::DEBUG,
                $op,
                variant = $variant
            );
            let __guard = __span.enter();
            $crate::__event!(
                target: $target,
                parent: &__span,
                $crate::__Level::DEBUG,
                phase = "enter",
                op = $op,
                variant = $variant,
                "auy_trace"
            );
            let __result = $body;
            let __elapsed_ns = $crate::now_ns().saturating_sub(__start);
            let __ok = __result.is_ok();
            drop(__guard);
            if __ok {
                $crate::__event!(
                    target: $target,
                    parent: &__span,
                    $crate::__Level::DEBUG,
                    phase = "exit",
                    op = $op,
                    variant = $variant,
                    elapsed_ns = __elapsed_ns,
                    outcome = "ok",
                    "auy_trace"
                );
            } else {
                $crate::__event!(
                    target: $target,
                    parent: &__span,
                    $crate::__Level::DEBUG,
                    phase = "exit",
                    op = $op,
                    variant = $variant,
                    elapsed_ns = __elapsed_ns,
                    outcome = "err",
                    error_type = "error",
                    "auy_trace"
                );
            }
            __result
        } else {
            $body
        }
    }};
}

/// Instrumenta uma função que não devolve `Result`.
#[macro_export]
macro_rules! auy_trace {
    (public, $module:literal, $op:literal, $body:block) => {{
        const TARGET: &str = concat!("auy-", $module);
        $crate::__auy_call!(TARGET, $op, "none", $body)
    }};
    (public, $module:literal, $op:literal, variant = $variant:literal, $body:block) => {{
        const TARGET: &str = concat!("auy-", $module);
        $crate::__auy_call!(TARGET, $op, $variant, $body)
    }};
    (internal, $module:literal, $op:literal, $body:block) => {{
        const TARGET: &str = concat!("auy-", $module, ".internal");
        $crate::__auy_call!(TARGET, $op, "none", $body)
    }};
    (internal, $module:literal, $op:literal, variant = $variant:literal, $body:block) => {{
        const TARGET: &str = concat!("auy-", $module, ".internal");
        $crate::__auy_call!(TARGET, $op, $variant, $body)
    }};
}

/// Instrumenta uma função que devolve `Result`, registrando `ok`/`err`.
#[macro_export]
macro_rules! auy_trace_result {
    (public, $module:literal, $op:literal, $body:block) => {{
        const TARGET: &str = concat!("auy-", $module);
        $crate::__auy_result!(TARGET, $op, "none", $body)
    }};
    (public, $module:literal, $op:literal, variant = $variant:literal, $body:block) => {{
        const TARGET: &str = concat!("auy-", $module);
        $crate::__auy_result!(TARGET, $op, $variant, $body)
    }};
    (internal, $module:literal, $op:literal, $body:block) => {{
        const TARGET: &str = concat!("auy-", $module, ".internal");
        $crate::__auy_result!(TARGET, $op, "none", $body)
    }};
    (internal, $module:literal, $op:literal, variant = $variant:literal, $body:block) => {{
        const TARGET: &str = concat!("auy-", $module, ".internal");
        $crate::__auy_result!(TARGET, $op, $variant, $body)
    }};
}
