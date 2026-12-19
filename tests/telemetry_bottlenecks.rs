//! Evidência de que a instrumentação identifica gargalos por operação.
//!
//! O relógio é determinístico (um passo configurável por leitura), então o ranking não depende
//! de tempo de parede: a operação marcada como lenta aparece no topo. A captura usa dispatcher
//! local; nenhum subscriber global é instalado. Este teste usa somente a API de `commons-auy`,
//! para que o único crate publicado não dependa de crates ainda não publicados.

#![allow(
    clippy::absolute_paths,
    clippy::assigning_clones,
    clippy::disallowed_macros,
    clippy::expect_used,
    clippy::missing_panics_doc,
    clippy::panic,
    clippy::print_stderr,
    clippy::used_underscore_binding,
    reason = "teste: captura, asserções e ranking impresso são a evidência do gargalo"
)]

use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use commons_auy::auy_trace;
use commons_auy::telemetry::{
    Clock, Field, Pseudonym, PseudonymKey, RedactionPolicy, Telemetry, set_clock,
};
use tracing::dispatcher::with_default;
use tracing::field::{Field as TracingField, Visit};
use tracing::{Dispatch, Event, Id, Level, Metadata, Subscriber};

struct StepClock {
    ticks: AtomicU64,
    step: AtomicU64,
}

impl Clock for StepClock {
    fn now_ns(&self) -> u64 {
        let step = self.step.load(Ordering::Relaxed);
        self.ticks.fetch_add(step, Ordering::Relaxed)
    }
}

static CLOCK: StepClock = StepClock {
    ticks: AtomicU64::new(0),
    step: AtomicU64::new(1),
};

fn step(nanos: u64) {
    CLOCK.step.store(nanos, Ordering::Relaxed);
}

#[derive(Clone, Default)]
struct Capture(Arc<Mutex<Vec<Sample>>>);

#[derive(Clone, Debug)]
struct Sample {
    target: String,
    op: String,
    phase: String,
    elapsed_ns: u64,
}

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
            let sample = Sample {
                target: event.metadata().target().to_owned(),
                op: fields.op,
                phase: fields.phase,
                elapsed_ns: fields.elapsed_ns,
            };
            drop(self.0.lock().map(|mut list| list.push(sample)));
        }
    }

    fn enter(&self, _: &Id) {}

    fn exit(&self, _: &Id) {}
}

fn rank(samples: &[Sample]) -> Vec<(String, u64)> {
    let mut totals: BTreeMap<String, u64> = BTreeMap::new();
    for sample in samples.iter().filter(|sample| sample.phase == "exit") {
        let total = totals.entry(sample.op.clone()).or_insert(0);
        *total = total.saturating_add(sample.elapsed_ns);
    }
    let mut ranked: Vec<(String, u64)> = totals.into_iter().collect();
    ranked.sort_by(|left, right| right.1.cmp(&left.1).then_with(|| left.0.cmp(&right.0)));
    ranked
}

#[test]
fn logs_rank_the_slowest_operation() {
    set_clock(&CLOCK);
    let capture = Capture::default();
    let dispatch = Dispatch::new(capture.clone());
    let key = PseudonymKey::try_new(b"chave-de-teste").expect("chave não vazia");
    let telemetry = Telemetry::default();

    with_default(&dispatch, || {
        step(1);
        let _field: Option<Field> = Field::from_key("op");
        let _outcome: Option<Field> = Field::from_key("outcome");
        let _projected = telemetry.project("op", "router.mount");
        let _redacted = RedactionPolicy::default().project("error.type", "user@example.com");
        let _cheap: u8 = auy_trace!(public, "telemetry", "telemetry.demo.cheap", { 1_u8 });

        // Gargalo artificial: a mesma medição, com passo de relógio 500× maior.
        step(500);
        drop(Pseudonym::new(&key, "cliente-123"));
    });

    let samples = capture
        .0
        .lock()
        .map_or_else(|_| Vec::new(), |list| list.clone());
    let ranked = rank(&samples);

    for (op, nanos) in &ranked {
        eprintln!("{op}: {nanos} ns");
    }

    assert!(
        ranked
            .iter()
            .any(|(op, nanos)| op == "telemetry.pseudonym.new" && *nanos >= 500)
    );
    assert!(
        ranked
            .first()
            .is_some_and(|(op, _)| op == "telemetry.pseudonym.new")
    );
    assert!(
        samples
            .iter()
            .any(|sample| sample.target == "auy-telemetry")
    );
    assert!(
        samples
            .iter()
            .any(|sample| sample.target == "auy-telemetry.internal")
    );
}
