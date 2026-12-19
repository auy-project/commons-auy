//! Regra pura de texto de uma linha: base de dica, reprodução e mensagem.

use crate::diagnostic::error::TextReason;
use telemetry_auy::auy_trace_result;

/// Valida um texto não vazio, de uma linha e até `max` bytes.
///
/// Uma linha é isto: nenhum byte de controle, inclusive quebra de linha, retorno de carro,
/// tabulação e `DEL`. O texto é `&str`, então a validade UTF-8 já é do tipo.
///
/// # Errors
///
/// Devolve [`TextReason::Empty`] para texto vazio, [`TextReason::TooLong`] acima de `max`
/// e [`TextReason::Control`] para byte de controle.
#[expect(
    clippy::redundant_pub_crate,
    reason = "a visibilidade pretendida é a do crate; `pub` seria superfície pública acidental"
)]
pub(crate) fn validate(value: &str, max: usize) -> Result<(), TextReason> {
    auy_trace_result!(internal, "diagnostic", "diagnostic.text.validate", {
        let len = value.len();
        if len == 0 {
            return Err(TextReason::Empty);
        }
        if len > max {
            return Err(TextReason::TooLong { len, max });
        }
        for byte in value.bytes() {
            if byte < 0x20 || byte == 0x7f {
                return Err(TextReason::Control);
            }
        }
        Ok(())
    })
}

#[cfg(test)]
#[path = "text.test.rs"]
mod tests;
