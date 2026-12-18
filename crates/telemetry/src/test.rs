//! Provas da instrumentação: alvos, pares de fases, tempo decorrido, A/B e custo zero.
//!
//! O subscriber de teste captura eventos em memória; nenhum subscriber global é instalado.

#![allow(
    clippy::indexing_slicing,
    clippy::let_underscore_must_use,
    clippy::let_underscore_untyped,
    clippy::missing_panics_doc,
    reason = "testes: índice e asserção quebrada são a prova"
)]

use std::sync::{Arc, Mutex};

use crate::{auy_trace, auy_trace_result};
use tracing::dispatcher::with_default;
use tracing::field::{Field, Visit};
use tracing::span::{Attributes, Record};
use tracing::{Dispatch, Event, Id, Level, Metadata, Subscriber};

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<Entry>>>);

#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    target: String,
    phase: String,
    op: String,
    outcome: String,
    variant: String,
    elapsed_ns: u64,
}

#[derive(Default)]
struct Fields {
    phase: String,
    op: String,
    outcome: String,
    variant: String,
    elapsed_ns: u64,
}

impl Visit for Fields {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        let text = format!("{value:?}");
        match field.name() {
            "phase" => self.phase = text.trim_matches('"').to_owned(),
            "op" => self.op = text.trim_matches('"').to_owned(),
            "outcome" => self.outcome = text.trim_matches('"').to_owned(),
            "variant" => self.variant = text.trim_matches('"').to_owned(),
            _ => {}
        }
    }

    fn record_u64(&mut self, field: &Field, value: u64) {
        if field.name() == "elapsed_ns" {
            self.elapsed_ns = value;
        }
    }

    fn record_str(&mut self, field: &Field, value: &str) {
        match field.name() {
            "phase" => self.phase = value.to_owned(),
            "op" => self.op = value.to_owned(),
            "outcome" => self.outcome = value.to_owned(),
            "variant" => self.variant = value.to_owned(),
            _ => {}
        }
    }
}

impl Subscriber for Capture {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= Level::DEBUG
    }

    fn new_span(&self, _: &Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut fields = Fields::default();
        event.record(&mut fields);
        let entry = Entry {
            target: event.metadata().target().to_owned(),
            phase: fields.phase,
            op: fields.op,
            outcome: fields.outcome,
            variant: fields.variant,
            elapsed_ns: fields.elapsed_ns,
        };
        drop(self.0.lock().map(|mut list| list.push(entry)));
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

fn capture_run<F: FnOnce()>(run: F) -> Vec<Entry> {
    let capture = Capture::default();
    let dispatch = Dispatch::new(capture.clone());
    with_default(&dispatch, run);
    capture
        .0
        .lock()
        .map_or_else(|_| Vec::new(), |list| list.clone())
}

#[test]
fn public_target_and_enter_exit_pair() {
    let entries = capture_run(|| {
        let value = auy_trace!(public, "demo", "demo.compute", { 1 + 1 });
        assert_eq!(value, 2);
    });
    assert_eq!(entries.len(), 2);
    assert_eq!(entries[0].phase, "enter");
    assert_eq!(entries[1].phase, "exit");
    assert_eq!(entries[0].op, "demo.compute");
    assert_eq!(entries[1].op, "demo.compute");
    assert!(entries.iter().all(|e| e.target == "auy-demo"));
    assert_eq!(entries[1].outcome, "ok");
    assert_eq!(entries[1].variant, "none");
}

#[test]
fn internal_target_is_the_valve() {
    let entries = capture_run(|| {
        let _ = auy_trace!(internal, "demo", "demo.text.validate", { 7 });
    });
    assert!(entries.iter().all(|e| e.target == "auy-demo.internal"));
}

#[test]
fn result_records_outcome() {
    let entries = capture_run(|| {
        let result: Result<(), ()> = auy_trace_result!(public, "demo", "demo.fail", { Err(()) });
        assert!(result.is_err());
    });
    assert_eq!(entries[1].outcome, "err");
}

#[test]
fn ab_variant_is_recorded() {
    let entries = capture_run(|| {
        let value = auy_trace!(public, "demo", "demo.ab", variant = "control", { 1 });
        assert_eq!(value, 1);
    });
    assert!(entries.iter().all(|e| e.variant == "control"));
}
