//! Contrato de tabela gerada: o insumo é normativo, a saída é derivada e datada por hash.
//!
//! **O que garante:** um cabeçalho canônico, sem timestamp, e a comparação entre o hash do
//! insumo e o hash declarado pela tabela. O arquivo gerado só é aceito se começa pelo
//! cabeçalho esperado e se o insumo ainda produz o mesmo hash.
//!
//! **O que não garante:** que o schema do insumo esteja correto, que o gerador produza a
//! tabela esperada, nem que o hash declarado tenha sido revisado por alguém. Ele prova
//! frescor, não correção.
//!
//! ```
//! use spec_auy::GeneratedTable;
//!
//! let spec = b"[[element]]\nname = \"p\"\n";
//! let table = GeneratedTable::new("spec/elements.toml", "tools/gen_spec.py", spec_auy::digest(spec));
//! let generated = format!("{}pub const ELEMENTS: usize = 1;\n", table.header());
//! assert!(table.verify(spec, &generated).is_ok());
//! assert!(table.verify(b"outra spec", &generated).is_err());
//! ```

#![no_std]
#![forbid(unsafe_code)]

extern crate alloc;

pub mod error;
pub mod table;

pub use error::Error;
pub use table::{GENERATED_MARKER, GeneratedTable, digest};
