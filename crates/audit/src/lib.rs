//! Relatório de auditoria: achados com regra nomeada, posição e ordem determinística.
//!
//! **O que garante:** `RuleId` é um nome validado do conjunto fechado de regras do crate;
//! `Report::ordered` devolve sempre a mesma sequência para o mesmo conjunto de achados,
//! independentemente da ordem de inserção, priorizando a posição no fonte e depois a ordem
//! declarada das regras. Regra fora da ordem declarada vai por último.
//!
//! **O que não garante:** que as regras estejam corretas, que todos os achados tenham sido
//! encontrados, nem que a posição seja comparável entre arquivos diferentes. O dono das regras
//! é quem as define e as testa.
//!
//! ```
//! use audit_auy::{Finding, Report, RuleId, Severity};
//!
//! let rule = RuleId::try_new("main_unique")?;
//! let mut report = Report::new();
//! report.push(Finding::new(rule, 0, Severity::Error));
//! let ordered = report.ordered(&[rule]);
//! assert_eq!(ordered.len(), 1);
//! # Ok::<(), audit_auy::Error>(())
//! ```

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod error;
pub mod report;
pub mod rule;

pub use error::Error;
pub use report::{Finding, Report, Severity};
pub use rule::RuleId;
