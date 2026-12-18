//! Paridade de migração: bytes são automáticos; DOM é evidência do consumidor.
//!
//! **O que garante:** a comparação de bytes é total e determinística, e o relatório distingue
//! o que foi medido (`Bytes`) do que exige julgamento (`Dom`) ou de uma pessoa (`Manual`).
//!
//! **O que não garante:** equivalência de DOM normalizado, que depende do parser do consumidor,
//! nem que duas saídas visualmente iguais sejam semanticamente iguais.
//!
//! ```
//! use parity_auy::ParityReport;
//!
//! let report = ParityReport::compare_bytes(b"<p>a</p>", b"<p>a</p>");
//! assert!(report.is_equal());
//! assert!(!ParityReport::manual().is_equal());
//! ```

#![no_std]
#![forbid(unsafe_code)]

pub mod report;

pub use report::{ParityMode, ParityOutcome, ParityReport, first_difference};
