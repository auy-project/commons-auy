//! Idioma do texto: etiqueta BCP 47 validada.

use alloc::borrow::Cow;
use core::fmt;

use crate::semantic::error::TextReason;
use telemetry_auy::auy_trace_result;

/// Tamanho máximo de uma etiqueta de idioma, em bytes (BCP 47).
pub(super) const MAX_LANG_LEN: usize = 35;

/// Etiqueta BCP 47 validada (`pt-BR`, `en`, `zh-Hans`).
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Lang(Cow<'static, str>);

impl Lang {
    /// Valida uma etiqueta.
    ///
    /// # Errors
    ///
    /// Devolve [`TextReason`] para vazio, acima de 35 bytes, com hífen nas pontas ou
    /// duplicado, ou com caractere fora de `[A-Za-z0-9-]`.
    pub fn try_new(value: impl Into<Cow<'static, str>>) -> Result<Self, TextReason> {
        auy_trace_result!(public, "semantic", "semantic.lang.try_new", {
            let value = value.into();
            validate(&value)?;
            Ok(Self(value))
        })
    }

    /// A etiqueta como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl fmt::Display for Lang {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// `langtag`: começa e termina por subtag, com hífens simples.
///
/// # Errors
///
/// Devolve [`TextReason::Empty`] para vazio, [`TextReason::TooLong`] acima de
/// [`MAX_LANG_LEN`] e [`TextReason::InvalidChar`] para hífen nas pontas, hífen duplicado
/// ou caractere fora de `[A-Za-z0-9-]`.
fn validate(value: &str) -> Result<(), TextReason> {
    auy_trace_result!(internal, "semantic", "semantic.lang.validate", {
        let len = value.len();
        if len == 0 {
            return Err(TextReason::Empty);
        }
        if len > MAX_LANG_LEN {
            return Err(TextReason::TooLong {
                len,
                max: MAX_LANG_LEN,
            });
        }
        match value.as_bytes().first() {
            Some(first) if first.is_ascii_alphabetic() => {}
            _ => return Err(TextReason::InvalidChar),
        }
        match value.as_bytes().last() {
            Some(last) if *last != b'-' => {}
            _ => return Err(TextReason::InvalidChar),
        }
        let mut previous_dash = false;
        for byte in value.bytes() {
            step(&mut previous_dash, byte)?;
        }
        Ok(())
    })
}

/// Um byte da etiqueta, com o estado do hífen anterior.
///
/// # Errors
///
/// Devolve [`TextReason::InvalidChar`] para hífen duplicado ou byte fora do alfabeto.
const fn step(previous_dash: &mut bool, byte: u8) -> Result<(), TextReason> {
    if byte == b'-' {
        if *previous_dash {
            return Err(TextReason::InvalidChar);
        }
        *previous_dash = true;
    } else if byte.is_ascii_alphanumeric() {
        *previous_dash = false;
    } else {
        return Err(TextReason::InvalidChar);
    }
    Ok(())
}

#[cfg(test)]
#[path = "lang.test.rs"]
mod tests;
