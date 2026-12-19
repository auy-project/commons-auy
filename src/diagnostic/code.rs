//! Código de erro: identificador estável de um conjunto fechado.

use core::fmt;

use crate::diagnostic::error::{CodeReason, Error};
use telemetry_auy::auy_trace_result;

/// Tamanho máximo de um código, em bytes.
pub(super) const MAX_CODE_LEN: usize = 64;

/// Código de erro validado, no formato `dominio.fato`.
///
/// O conjunto de códigos válidos é fechado por crate; este tipo impede que um `&str`
/// arbitrário atravesse a fronteira do envelope. Cada módulo declara seus códigos como
/// constantes e um teste garante que todos validam.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Code(&'static str);

impl Code {
    /// Valida um código estático no formato `dominio.fato`.
    ///
    /// O texto deve viver por `'static`: o tipo guarda a fatia, não uma cópia.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidCode`] quando o formato é inválido.
    ///
    /// ```
    /// use commons_auy::diagnostic::Code;
    ///
    /// let code = Code::try_new("asset.missing")?;
    /// assert_eq!(code.as_str(), "asset.missing");
    /// # Ok::<(), commons_auy::diagnostic::Error>(())
    /// ```
    pub fn try_new(value: &'static str) -> Result<Self, Error> {
        auy_trace_result!(public, "diagnostic", "diagnostic.code.try_new", {
            match validate(value) {
                Ok(()) => Ok(Self(value)),
                Err(reason) => Err(Error::InvalidCode { value, reason }),
            }
        })
    }

    /// O código como texto.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for Code {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

/// `dominio.fato`: segmentos separados por ponto, cada um começando por letra minúscula.
///
/// # Errors
///
/// Devolve o primeiro [`CodeReason`] encontrado: vazio, longo demais, segmento vazio ou
/// caractere fora do alfabeto.
fn validate(value: &str) -> Result<(), CodeReason> {
    auy_trace_result!(internal, "diagnostic", "diagnostic.code.validate", {
        let bytes = value.as_bytes();
        if bytes.is_empty() {
            return Err(CodeReason::Empty);
        }
        if bytes.len() > MAX_CODE_LEN {
            return Err(CodeReason::TooLong);
        }
        for segment in value.split('.') {
            validate_segment(segment)?;
        }
        Ok(())
    })
}

/// Um segmento: começa por letra minúscula, segue com `[a-z0-9_]`.
///
/// # Errors
///
/// Devolve [`CodeReason::EmptySegment`] para segmento vazio e [`CodeReason::InvalidChar`]
/// para o primeiro byte fora do formato.
fn validate_segment(segment: &str) -> Result<(), CodeReason> {
    auy_trace_result!(
        internal,
        "diagnostic",
        "diagnostic.code.validate_segment",
        {
            let mut bytes = segment.bytes();
            match bytes.next() {
                Some(first) if first.is_ascii_lowercase() => {}
                Some(_) => return Err(CodeReason::InvalidChar),
                None => return Err(CodeReason::EmptySegment),
            }
            for byte in bytes {
                if !(byte == b'_' || byte.is_ascii_digit() || byte.is_ascii_lowercase()) {
                    return Err(CodeReason::InvalidChar);
                }
            }
            Ok(())
        }
    )
}

#[cfg(test)]
#[path = "code.test.rs"]
mod tests;
