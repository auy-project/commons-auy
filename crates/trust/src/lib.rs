//! Registro de política para allowlists: quem decide, qual versão e quando reavaliar.
//!
//! **O que garante:** uma política só existe com dono, versão de allowlist e gatilho de
//! reavaliação, todos não vazios e de uma linha. O registro é dado validado, não autoridade.
//!
//! **O que não garante:** que o dono seja alcançável, que a versão corresponda ao conteúdo real
//! da allowlist nem que o gatilho seja observável. Um registro preenchido não é um selo.
//!
//! ```
//! use trust_auy::PolicyRecord;
//!
//! let policy = PolicyRecord::try_new(
//!     "auy-router",
//!     "2026-12-18",
//!     "novo tipo de conteúdo aceito no registro",
//! )?;
//! assert_eq!(policy.owner().as_str(), "auy-router");
//! # Ok::<(), trust_auy::Error>(())
//! ```

#![no_std]
#![forbid(unsafe_code)]

pub mod error;
pub mod policy;

pub use error::{Error, TextReason};
pub use policy::{Owner, PolicyRecord};
