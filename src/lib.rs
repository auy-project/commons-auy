//! Contratos transversais AUY em uma única superfície publicável.
//!
//! **O que garante:** erro, operação, semântica, auditoria, paridade, cache, confiança,
//! agente, tabela gerada e telemetria têm uma forma validada de existir e ser nomeada.
//!
//! **O que não garante:** I/O, relógio de parede, ambiente, autorização ou efeito no mundo.
//! O consumidor escolhe adaptadores e composition root.
//!
//! A documentação publicada no docs.rs traz exemplos por namespace e por operação; o `MODULE.md`
//! de cada módulo registra dono, invariantes e comandos de prova. Nenhuma função executa I/O por
//! importação.
//!
//! ```
//! use commons_auy::cache::CacheClass;
//!
//! assert_eq!(CacheClass::Public.cache_control(), "public, no-cache");
//! ```
//!
#![forbid(unsafe_code)]
#![deny(missing_docs, unreachable_pub)]
#![doc(html_root_url = "https://docs.rs/commons-auy/0.1.1")]

extern crate alloc;

// As macros de telemetria são contrato do crate e expandem para `$crate`.
// O alias mantém os módulos internos escrevendo `use telemetry_auy::...`.
extern crate self as telemetry_auy;

/// Contratos de telemetria: spans DEBUG, allowlist, redação e pseudonimização.
#[macro_use]
pub mod telemetry;

/// Vocabulário de agente: fragmentos, eventos, estados e confirmação tipada.
pub mod agent;
/// Relatório de auditoria com ordem determinística.
pub mod audit;
/// Classe de cache e header derivado.
pub mod cache;
/// Envelope de erro canônico.
pub mod diagnostic;
/// Identidade canônica `module.operation`.
pub mod operation;
/// Paridade medida, julgada e manual.
pub mod parity;
/// Nó semântico e projeções derivadas.
pub mod semantic;
/// Cabeçalho e frescor de tabela gerada.
pub mod spec;
/// Adaptador OTLP opcional; `init` só existe com a feature `otlp`.
pub mod telemetry_otel;
/// Registro de política para allowlists.
pub mod trust;

#[doc(hidden)]
pub use telemetry::now_ns;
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
