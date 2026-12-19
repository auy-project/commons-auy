//! Tabela gerada: cabeçalho e hash do insumo, sem conhecer o schema.

use alloc::format;
use alloc::string::String;
use core::fmt::Write as _;

use sha2::{Digest as _, Sha256};

use crate::spec::error::Error;
use telemetry_auy::{auy_trace, auy_trace_result};

/// Marcador que identifica arquivo derivado.
pub const GENERATED_MARKER: &str = "@generated";

/// Metadados de uma tabela gerada a partir de um insumo normativo.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GeneratedTable {
    source: &'static str,
    generator: &'static str,
    sha256: [u8; 32],
}

impl GeneratedTable {
    /// Declara a tabela, o gerador e o hash do insumo.
    #[must_use]
    pub const fn new(source: &'static str, generator: &'static str, sha256: [u8; 32]) -> Self {
        Self {
            source,
            generator,
            sha256,
        }
    }

    /// Cabeçalho canônico: ASCII, sem timestamp e sem caminho absoluto.
    #[must_use]
    pub fn header(&self) -> String {
        auy_trace!(public, "spec", "spec.table.header", {
            format!(
                "// {GENERATED_MARKER} by {} from {} - do not edit\n",
                self.generator, self.source
            )
        })
    }

    /// Hash declarado, em hexadecimal minúsculo.
    #[must_use]
    pub fn sha256_hex(&self) -> String {
        auy_trace!(public, "spec", "spec.table.sha256_hex", {
            hex(&self.sha256)
        })
    }

    /// O arquivo gerado corresponde ao insumo atual?
    ///
    /// # Errors
    ///
    /// Devolve [`Error::DigestMismatch`] quando o insumo mudou e
    /// [`Error::HeaderMismatch`] quando o arquivo não começa pelo cabeçalho canônico.
    pub fn verify(&self, spec: &[u8], generated: &str) -> Result<(), Error> {
        auy_trace_result!(public, "spec", "spec.table.verify", {
            let actual = digest(spec);
            if actual != self.sha256 {
                return Err(Error::DigestMismatch {
                    expected: self.sha256_hex(),
                    actual: hex(&actual),
                });
            }
            if !generated.starts_with(&self.header()) {
                return Err(Error::HeaderMismatch);
            }
            Ok(())
        })
    }
}

/// SHA-256 do insumo.
#[must_use]
pub fn digest(input: &[u8]) -> [u8; 32] {
    auy_trace!(public, "spec", "spec.table.digest", {
        Sha256::digest(input).into()
    })
}

fn hex(bytes: &[u8]) -> String {
    auy_trace!(internal, "spec", "spec.table.hex", {
        let mut out = String::with_capacity(bytes.len().saturating_mul(2));
        for byte in bytes {
            if write!(out, "{byte:02x}").is_err() {
                return out;
            }
        }
        out
    })
}

#[cfg(test)]
#[path = "table.test.rs"]
mod tests;
