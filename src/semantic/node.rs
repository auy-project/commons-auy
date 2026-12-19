//! O nó: forma única do MAIA 06 §3, validada na entrada.

use alloc::borrow::Cow;
use alloc::vec::Vec;
use core::fmt;

use crate::semantic::alternative::Alternative;
use crate::semantic::error::{Error, Field, TextReason};
use crate::semantic::lang::Lang;
use crate::semantic::nature::Nature;
use crate::semantic::status::Status;
use telemetry_auy::auy_trace_result;

/// Tamanho máximo do id do nó, em bytes.
pub(super) const MAX_ID_LEN: usize = 128;
/// Tamanho máximo do nome, em bytes.
pub(super) const MAX_NAME_LEN: usize = 256;

/// Token canônico do nó, compartilhado com AST, contrato, tabela, teste, CLI e rótulo.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct NodeId(Cow<'static, str>);

impl NodeId {
    /// Valida um id: começa por letra minúscula, segue `[a-z0-9_.-]`, até 128 bytes.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidField`] com `field: id` para o motivo encontrado.
    pub fn try_new(value: impl Into<Cow<'static, str>>) -> Result<Self, Error> {
        auy_trace_result!(public, "semantic", "semantic.node.id.try_new", {
            let value = value.into();
            validate_id(&value).map_err(|reason| Error::InvalidField {
                field: Field::Id,
                reason,
            })?;
            Ok(Self(value))
        })
    }

    /// O id como texto.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_ref()
    }
}

impl fmt::Display for NodeId {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.as_str())
    }
}

/// Entrada do nó, antes da validação.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SemanticNodeInput {
    /// Token canônico.
    pub id: Cow<'static, str>,
    /// Nome legível: o que é, não como parece.
    pub name: Cow<'static, str>,
    /// Papel determinável por programa.
    pub nature: Nature,
    /// Equivalente textual do valor.
    pub value: Cow<'static, str>,
    /// Idioma do texto, BCP 47.
    pub lang: Cow<'static, str>,
    /// Estado observável, quando existe.
    pub status: Option<Status>,
    /// Alternativas por mídia.
    pub alternative: Vec<Alternative>,
}

/// Nó com significado: a mesma forma para toda superfície.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct SemanticNode {
    id: NodeId,
    name: Cow<'static, str>,
    nature: Nature,
    value: Cow<'static, str>,
    lang: Lang,
    status: Option<Status>,
    alternative: Vec<Alternative>,
}

impl SemanticNode {
    /// Valida a entrada e constrói o nó.
    ///
    /// # Errors
    ///
    /// Devolve [`Error`] para campo inválido ou mídia sem alternativa.
    pub fn try_new(input: SemanticNodeInput) -> Result<Self, Error> {
        auy_trace_result!(public, "semantic", "semantic.node.try_new", {
            let id = NodeId::try_new(input.id)?;
            validate_name(&input.name)?;
            let lang = Lang::try_new(input.lang).map_err(|reason| Error::InvalidField {
                field: Field::Lang,
                reason,
            })?;
            if input.nature == Nature::Media && input.alternative.is_empty() {
                return Err(Error::MissingAlternative);
            }
            Ok(Self {
                id,
                name: input.name,
                nature: input.nature,
                value: input.value,
                lang,
                status: input.status,
                alternative: input.alternative,
            })
        })
    }

    /// Token canônico.
    #[must_use]
    pub const fn id(&self) -> &NodeId {
        &self.id
    }

    /// Nome legível.
    #[must_use]
    pub fn name(&self) -> &str {
        self.name.as_ref()
    }

    /// Papel determinável por programa.
    #[must_use]
    pub const fn nature(&self) -> Nature {
        self.nature
    }

    /// Equivalente textual do valor.
    #[must_use]
    pub fn value(&self) -> &str {
        self.value.as_ref()
    }

    /// Idioma do texto.
    #[must_use]
    pub const fn lang(&self) -> &Lang {
        &self.lang
    }

    /// Estado observável.
    #[must_use]
    pub const fn status(&self) -> Option<Status> {
        self.status
    }

    /// Alternativas por mídia.
    #[must_use]
    pub fn alternatives(&self) -> &[Alternative] {
        &self.alternative
    }
}

/// `id`: começa por letra minúscula, segue `[a-z0-9_.-]`, até [`MAX_ID_LEN`].
///
/// # Errors
///
/// Devolve o primeiro [`TextReason`]: vazio, acima do limite ou caractere inválido.
fn validate_id(value: &str) -> Result<(), TextReason> {
    auy_trace_result!(internal, "semantic", "semantic.node.validate_id", {
        if value.is_empty() {
            return Err(TextReason::Empty);
        }
        if value.len() > MAX_ID_LEN {
            return Err(TextReason::TooLong {
                len: value.len(),
                max: MAX_ID_LEN,
            });
        }
        let mut bytes = value.bytes();
        match bytes.next() {
            Some(first) if first.is_ascii_lowercase() => {}
            Some(_) => return Err(TextReason::InvalidChar),
            None => return Err(TextReason::Empty),
        }
        for byte in bytes {
            if !(byte.is_ascii_lowercase()
                || byte.is_ascii_digit()
                || matches!(byte, b'_' | b'.' | b'-'))
            {
                return Err(TextReason::InvalidChar);
            }
        }
        Ok(())
    })
}

/// Nome legível: não vazio, uma linha, até [`MAX_NAME_LEN`].
///
/// # Errors
///
/// Devolve [`Error::InvalidField`] com `field: name` para vazio, acima do limite ou
/// byte de controle.
fn validate_name(value: &str) -> Result<(), Error> {
    auy_trace_result!(internal, "semantic", "semantic.node.validate_name", {
        let reason = if value.is_empty() {
            Some(TextReason::Empty)
        } else if value.len() > MAX_NAME_LEN {
            Some(TextReason::TooLong {
                len: value.len(),
                max: MAX_NAME_LEN,
            })
        } else if value.bytes().any(|byte| byte < 0x20 || byte == 0x7f) {
            Some(TextReason::Control)
        } else {
            None
        };
        reason.map_or(Ok(()), |reason| {
            Err(Error::InvalidField {
                field: Field::Name,
                reason,
            })
        })
    })
}

#[cfg(test)]
#[path = "node.test.rs"]
mod tests;
