//! Classe de cache AUY: um conjunto fechado, um header derivado.
//!
//! **O que garante:** `CacheClass` é o único vocabulário de cacheabilidade; `cache_control`
//! é uma função total sobre ele (nova variante sem header não compila) e `allows_revalidation`
//! é falsa para `NoStore`.
//!
//! **O que não garante:** que o adaptador aplique o header, que o validador exista, nem que
//! `private` seja suficiente para dado sensível. A política de origem continua no router.
//!
//! ```
//! use cache_auy::CacheClass;
//!
//! assert_eq!(CacheClass::Public.cache_control(), "public, no-cache");
//! assert!(!CacheClass::NoStore.allows_revalidation());
//! ```

#![no_std]
#![forbid(unsafe_code)]

pub mod class;
pub use class::CacheClass;
