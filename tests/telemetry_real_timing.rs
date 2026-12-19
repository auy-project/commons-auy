//! Evidência com relógio real: `elapsed_ns` chega ao subscriber para cada operação.
//!
//! Nenhum limite de tempo é assertido; a prova é que o ranking existe, está completo e a operação
//! de maior custo na carga aparece nele. Este teste usa somente `commons-auy`, para manter o
//! único crate publicável sem dependências de crates ainda não publicados.

#![allow(
    clippy::absolute_paths,
    clippy::assigning_clones,
    clippy::disallowed_macros,
    clippy::expect_used,
    clippy::missing_panics_doc,
    clippy::panic,
    clippy::print_stderr,
    reason = "teste: asserções e ranking impresso são a evidência da medição"
)]

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use commons_auy::telemetry::{Field, PolicyFields, Pseudonym, PseudonymKey};
use tracing::dispatcher::with_default;
use tracing::field::{Field as TracingField, Visit};
use tracing::{Dispatch, Event, Id, Level, Metadata, Subscriber};

type Samples = Arc<Mutex<Vec<(String, u64)>>>;

#[derive(Clone, Default)]
struct Capture(Samples);

#[derive(Default)]
struct Fields {
    op: String,
    phase: String,
    elapsed_ns: u64,
}

impl Visit for Fields {
    fn record_debug(&mut self, field: &TracingField, value: &dyn core::fmt::Debug) {
        let text = format!("{value:?}");
        match field.name() {
            "op" => self.op = text.trim_matches('"').to_owned(),
            "phase" => self.phase = text.trim_matches('"').to_owned(),
            _ => {}
        }
    }

    fn record_str(&mut self, field: &TracingField, value: &str) {
        match field.name() {
            "op" => self.op = value.to_owned(),
            "phase" => self.phase = value.to_owned(),
            _ => {}
        }
    }

    fn record_u64(&mut self, field: &TracingField, value: u64) {
        if field.name() == "elapsed_ns" {
            self.elapsed_ns = value;
        }
    }
}

impl Subscriber for Capture {
    fn enabled(&self, metadata: &Metadata<'_>) -> bool {
        *metadata.level() <= Level::DEBUG
    }

    fn new_span(&self, _: &tracing::span::Attributes<'_>) -> Id {
        Id::from_u64(1)
    }

    fn record(&self, _: &Id, _: &tracing::span::Record<'_>) {}

    fn record_follows_from(&self, _: &Id, _: &Id) {}

    fn event(&self, event: &Event<'_>) {
        let mut fields = Fields::default();
        event.record(&mut fields);
        if fields.phase == "exit" {
            drop(
                self.0
                    .lock()
                    .map(|mut list| list.push((fields.op, fields.elapsed_ns))),
            );
        }
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

#[test]
fn real_clock_timing_reaches_the_subscriber() {
    let key = PseudonymKey::try_new(b"chave-de-teste").expect("chave não vazia");
    let capture = Capture::default();
    let dispatch = Dispatch::new(capture.clone());
    with_default(&dispatch, || {
        for _ in 0..500_u32 {
            let _field = Field::from_key("op");
            let _allowed = PolicyFields::default().allows_key("op");
            let _pseudonym = Pseudonym::new(&key, "cliente-123");
        }
    });

    let mut totals: BTreeMap<String, u64> = BTreeMap::new();
    let samples = capture
        .0
        .lock()
        .map_or_else(|_| Vec::new(), |list| list.clone());
    for (op, nanos) in &samples {
        let total = totals.entry(op.clone()).or_insert(0);
        *total = total.saturating_add(*nanos);
    }
    let mut ranked: Vec<(String, u64)> = totals.into_iter().collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    for (op, nanos) in &ranked {
        eprintln!("{op}: {nanos} ns");
    }

    assert!(!ranked.is_empty());
    assert!(
        ranked
            .iter()
            .any(|(op, _)| op == "telemetry.field.from_key")
    );
    assert!(ranked.iter().any(|(op, _)| op == "telemetry.pseudonym.new"));
}
