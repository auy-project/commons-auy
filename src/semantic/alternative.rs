//! Alternativa por mídia: descrição, transcrição ou legenda, com idioma.

use alloc::borrow::Cow;
use core::fmt;

use crate::semantic::error::{Error, Field, TextReason};
use crate::semantic::lang::Lang;
use telemetry_auy::auy_trace_result;

/// Tamanho máximo do texto de uma alternativa, em bytes.
pub(super) const MAX_ALTERNATIVE_TEXT_LEN: usize = 512;

/// Mídia que precisa de alternativa.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Media {
    /// Imagem.
    Image,
    /// Áudio.
    Audio,
    /// Vídeo.
    Video,
}

impl Media {
    /// Token estável.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Image => "image",
            Self::Audio => "audio",
            Self::Video => "video",
        }
    }
}

/// Tipo de alternativa que a mídia aceita.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AlternativeKind {
    /// Descrição da imagem.
    Description,
    /// Transcrição do áudio.
    Transcript,
    /// Legenda do vídeo.
    Caption,
}

impl AlternativeKind {
    /// Token estável.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Description => "description",
            Self::Transcript => "transcript",
            Self::Caption => "caption",
        }
    }
}

/// Uma alternativa de mídia, já validada.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Alternative {
    media: Media,
    kind: AlternativeKind,
    text: Cow<'static, str>,
    lang: Lang,
}

impl Alternative {
    /// Valida uma alternativa.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidField`] para texto vazio, multilinha ou acima do limite.
    pub fn try_new(
        media: Media,
        kind: AlternativeKind,
        text: impl Into<Cow<'static, str>>,
        lang: Lang,
    ) -> Result<Self, Error> {
        auy_trace_result!(public, "semantic", "semantic.alternative.try_new", {
            let text = text.into();
            validate_text(&text).map_err(|reason| Error::InvalidField {
                field: Field::AlternativeText,
                reason,
            })?;
            Ok(Self {
                media,
                kind,
                text,
                lang,
            })
        })
    }

    /// Mídia descrita.
    #[must_use]
    pub const fn media(&self) -> Media {
        self.media
    }

    /// Tipo da alternativa.
    #[must_use]
    pub const fn kind(&self) -> AlternativeKind {
        self.kind
    }

    /// Texto da alternativa.
    #[must_use]
    pub fn text(&self) -> &str {
        self.text.as_ref()
    }

    /// Idioma do texto.
    #[must_use]
    pub const fn lang(&self) -> &Lang {
        &self.lang
    }
}

impl fmt::Display for Alternative {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.media.as_str())?;
        formatter.write_str(":")?;
        formatter.write_str(self.kind.as_str())?;
        formatter.write_str(" (")?;
        formatter.write_str(self.lang.as_str())?;
        formatter.write_str(")")
    }
}

/// Texto da alternativa: não vazio, uma linha, até [`MAX_ALTERNATIVE_TEXT_LEN`].
///
/// # Errors
///
/// Devolve [`TextReason::Empty`] para vazio, [`TextReason::TooLong`] acima do limite e
/// [`TextReason::Control`] para byte de controle.
fn validate_text(value: &str) -> Result<(), TextReason> {
    auy_trace_result!(
        internal,
        "semantic",
        "semantic.alternative.validate_text",
        {
            let len = value.len();
            if len == 0 {
                return Err(TextReason::Empty);
            }
            if len > MAX_ALTERNATIVE_TEXT_LEN {
                return Err(TextReason::TooLong {
                    len,
                    max: MAX_ALTERNATIVE_TEXT_LEN,
                });
            }
            for byte in value.bytes() {
                if byte < 0x20 || byte == 0x7f {
                    return Err(TextReason::Control);
                }
            }
            Ok(())
        }
    )
}
