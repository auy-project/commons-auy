//! Identidade canônica de operação: `module.operation`.
//!
//! **O que garante:** um `OperationId` só existe validado; o módulo dono e a operação são
//! segmentos não vazios de `[a-z0-9_]`, começando por letra minúscula. O mesmo id nomeia span,
//! log, tool e evento, então não há segunda grafia para a mesma operação.
//!
//! **O que não garante:** que a operação exista no registry de um crate, nem que dois módulos
//! não declarem o mesmo id. A unicidade é do registry que os reúne.
//!
//! ```
//! use operation_auy::OperationId;
//!
//! let id = OperationId::try_new("router.search")?;
//! assert_eq!(id.as_str(), "router.search");
//! assert_eq!(id.module().as_str(), "router");
//! assert_eq!(id.operation(), "search");
//! # Ok::<(), operation_auy::Error>(())
//! ```

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod error;
pub mod id;

pub use error::{Error, IdReason};
pub use id::{MAX_OPERATION_ID_LEN, ModuleName, OperationId};
