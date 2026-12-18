use std::sync::{LazyLock, OnceLock};

/// Costura de relógio: o root injeta a implementação; a biblioteca nunca chama `now()` direto.
pub trait Clock: Send + Sync {
    /// Nanossegundos monotonicamente crescendo desde uma origem fixa.
    fn now_ns(&self) -> u64;
}

/// Implementação padrão.
pub struct StdClock;

impl Clock for StdClock {
    #[allow(
        clippy::disallowed_methods,
        reason = "StdClock é a implementação da porta Clock; único ponto que lê o tempo"
    )]
    fn now_ns(&self) -> u64 {
        static START: LazyLock<std::time::Instant> = LazyLock::new(std::time::Instant::now);
        u64::try_from(START.elapsed().as_nanos()).unwrap_or(u64::MAX)
    }
}

static CLOCK: OnceLock<&'static dyn Clock> = OnceLock::new();

/// Instala o relógio uma vez no composition root. Chamadas posteriores são ignoradas.
pub fn set_clock(clock: &'static dyn Clock) {
    let _installed: Result<(), &'static dyn Clock> = CLOCK.set(clock);
}

/// Nanossegundos do relógio instalado, ou do relógio padrão.
pub fn now_ns() -> u64 {
    CLOCK
        .get()
        .map_or_else(|| StdClock.now_ns(), |clock| clock.now_ns())
}
