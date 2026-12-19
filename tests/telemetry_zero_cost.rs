//! Prova de custo zero: sem subscriber que aceite DEBUG, a macro não lê o relógio.
//!
//! Binário de teste separado porque `set_clock` é global e instalado uma única vez.

#![allow(
    clippy::disallowed_macros,
    clippy::missing_panics_doc,
    clippy::panic,
    reason = "teste: panic é a prova de que o relógio não foi lido"
)]

use commons_auy::telemetry::{Clock, set_clock};
use commons_auy::{auy_trace, auy_trace_result};

struct PanicClock;

impl Clock for PanicClock {
    fn now_ns(&self) -> u64 {
        panic!("relógio lido sem subscriber");
    }
}

static PANIC: PanicClock = PanicClock;

#[test]
fn disabled_probe_never_reads_the_clock() {
    set_clock(&PANIC);
    let value = auy_trace!(public, "demo", "demo.off", { 40 + 2 });
    assert_eq!(value, 42);
    let result: Result<u8, ()> = auy_trace_result!(public, "demo", "demo.off", { Ok(7) });
    assert_eq!(result, Ok(7));
}
