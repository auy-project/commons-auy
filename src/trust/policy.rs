//! Registro de política: dono, versão de allowlist e gatilho de reavaliação.

use core::fmt;

use crate::trust::error::{Error, TextReason};
use telemetry_auy::auy_trace_result;

/// Limite de um campo do registro, em bytes.
const MAX_FIELD_LEN: usize = 128;

/// Dono nomeado de uma política.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Owner(&'static str);

impl Owner {
    /// Valida um dono: texto curto, não vazio, de uma linha.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::InvalidOwner`] quando vazio, multilinha ou acima do limite.
    pub fn try_new(value: &'static str) -> Result<Self, Error> {
        auy_trace_result!(public, "trust", "trust.owner.try_new", {
            match validate(value) {
                Ok(()) => Ok(Self(value)),
                Err(reason) => Err(Error::InvalidOwner(reason)),
            }
        })
    }

    /// O dono como texto.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        self.0
    }
}

impl fmt::Display for Owner {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.0)
    }
}

/// Política de uma allowlist: quem responde, qual versão e o que força reavaliação.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PolicyRecord {
    owner: Owner,
    allowlist_version: &'static str,
    revalidate_on: &'static str,
}

impl PolicyRecord {
    /// Declara uma política completa: dono, versão da allowlist e gatilho de reavaliação.
    ///
    /// O registro é dado validado, não autoridade: quem autoriza é o destino da requisição.
    ///
    /// # Errors
    ///
    /// Devolve [`Error`] quando qualquer campo é vazio, multilinha ou acima do limite.
    ///
    /// ```
    /// use commons_auy::trust::PolicyRecord;
    ///
    /// let policy = PolicyRecord::try_new("seguranca", "2026-12", "mudanca de schema")?;
    /// assert_eq!(policy.owner().as_str(), "seguranca");
    /// # Ok::<(), commons_auy::trust::Error>(())
    /// ```
    pub fn try_new(
        owner: &'static str,
        allowlist_version: &'static str,
        revalidate_on: &'static str,
    ) -> Result<Self, Error> {
        auy_trace_result!(public, "trust", "trust.policy.try_new", {
            validate(allowlist_version).map_err(Error::InvalidVersion)?;
            validate(revalidate_on).map_err(Error::InvalidTrigger)?;
            Ok(Self {
                owner: Owner::try_new(owner)?,
                allowlist_version,
                revalidate_on,
            })
        })
    }

    /// Dono da política.
    #[must_use]
    pub const fn owner(&self) -> &Owner {
        &self.owner
    }

    /// Versão da allowlist à qual a política se aplica.
    #[must_use]
    pub const fn allowlist_version(&self) -> &'static str {
        self.allowlist_version
    }

    /// O que força reavaliação.
    #[must_use]
    pub const fn revalidate_on(&self) -> &'static str {
        self.revalidate_on
    }
}

/// Texto curto de uma linha.
///
/// # Errors
///
/// Devolve [`TextReason::Empty`] para vazio, [`TextReason::TooLong`] acima de
/// [`MAX_FIELD_LEN`] e [`TextReason::Control`] para byte de controle.
fn validate(value: &str) -> Result<(), TextReason> {
    auy_trace_result!(internal, "trust", "trust.policy.validate", {
        let len = value.len();
        if len == 0 {
            return Err(TextReason::Empty);
        }
        if len > MAX_FIELD_LEN {
            return Err(TextReason::TooLong {
                len,
                max: MAX_FIELD_LEN,
            });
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
#[path = "policy.test.rs"]
mod tests;
