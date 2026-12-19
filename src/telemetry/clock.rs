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

/// Instala o relógio uma vez no composition root; chamadas posteriores são ignoradas.
///
/// O valor deve viver por `'static` porque a biblioteca guarda apenas a referência. Isto é uma
/// costura de teste e de infraestrutura, não um subscriber global: nenhum span é gerado aqui.
///
/// ```
/// use commons_auy::telemetry::{set_clock, Clock};
///
/// struct FixedClock;
/// impl Clock for FixedClock {
///     fn now_ns(&self) -> u64 { 42 }
/// }
/// static FIXED: FixedClock = FixedClock;
/// set_clock(&FIXED);
/// ```
pub fn set_clock(clock: &'static dyn Clock) {
    let _installed: Result<(), &'static dyn Clock> = CLOCK.set(clock);
}

/// Nanossegundos monotonicamente crescentes do relógio instalado, ou de [`StdClock`].
///
/// Não é hora de parede: a origem é fixa e o valor serve para medir elapsed, nunca para correlacionar
/// com relógios externos.
///
/// ```
/// use commons_auy::telemetry::now_ns;
///
/// let start = now_ns();
/// assert!(now_ns() >= start);
/// ```
pub fn now_ns() -> u64 {
    CLOCK
        .get()
        .map_or_else(|| StdClock.now_ns(), |clock| clock.now_ns())
}
