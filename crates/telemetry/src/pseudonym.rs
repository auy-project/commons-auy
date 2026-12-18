/// Correlação estável sem enviar dado de baixa entropia cru.
///
/// O pseudônimo é HMAC-SHA256 com chave secreta fornecida pelo composition root. Nenhuma chave é
/// derivada do ambiente dentro da biblioteca.
use core::fmt;

use hmac::{Hmac, Mac};
use sha2::Sha256;

use crate::auy_trace;
use crate::auy_trace_result;

/// Erro da chave de pseudonimização.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// Chave vazia: correlação sem segredo não é pseudônimo.
    EmptyKey,
}

impl Error {
    /// Código estável no formato `dominio.fato`.
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::EmptyKey => "telemetry.empty_pseudonym_key",
        }
    }

    /// Saída de processo sugerida: `2`, entrada inválida.
    #[must_use]
    pub const fn exit_code(self) -> u8 {
        2
    }

    /// Repetir a operação não muda uma chave vazia.
    #[must_use]
    pub const fn retryable(self) -> bool {
        false
    }

    /// Comando que reproduz a falha.
    #[must_use]
    pub const fn reproduce(self) -> &'static str {
        "cargo test -p telemetry-auy"
    }

    /// Próximo passo, sem repetir valor sensível.
    #[must_use]
    pub const fn hint(self) -> &'static str {
        "Forneça uma chave HMAC secreta não vazia no composition root."
    }
}

impl fmt::Display for Error {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("chave de pseudônimo vazia")
    }
}

impl std::error::Error for Error {}

/// Chave HMAC secreta, conhecida somente pelo composition root.
#[derive(Clone)]
pub struct PseudonymKey {
    bytes: Vec<u8>,
}

impl PseudonymKey {
    /// Aceita qualquer chave não vazia; a entropia é responsabilidade do root.
    ///
    /// # Errors
    ///
    /// Devolve [`Error::EmptyKey`] para uma fatia vazia.
    pub fn try_new(bytes: &[u8]) -> Result<Self, Error> {
        auy_trace_result!(public, "telemetry", "telemetry.pseudonym.key", {
            if bytes.is_empty() {
                Err(Error::EmptyKey)
            } else {
                Ok(Self {
                    bytes: bytes.to_vec(),
                })
            }
        })
    }
}

/// HMAC-SHA256 de um valor correlacionável.
#[derive(Clone, PartialEq, Eq)]
pub struct Pseudonym([u8; 32]);

impl Pseudonym {
    /// Calcula o pseudônimo com a chave dada.
    ///
    /// # Panics
    ///
    /// Não panica com chaves construídas por [`PseudonymKey::try_new`]: o tamanho arbitrário é
    /// aceito pelo HMAC e a chave vazia é recusada no construtor.
    #[must_use]
    pub fn new(key: &PseudonymKey, value: &str) -> Self {
        auy_trace!(public, "telemetry", "telemetry.pseudonym.new", {
            #[allow(
                clippy::expect_used,
                reason = "try_new recusa chave vazia; HMAC aceita qualquer outro comprimento"
            )]
            let mut mac = Hmac::<Sha256>::new_from_slice(&key.bytes).expect("chave HMAC válida");
            mac.update(value.as_bytes());
            let digest = mac.finalize().into_bytes();
            let mut bytes = [0_u8; 32];
            bytes.copy_from_slice(digest.as_slice());
            Self(bytes)
        })
    }

    /// Bytes do HMAC, para comparação determinística.
    #[must_use]
    pub const fn as_bytes(&self) -> &[u8; 32] {
        &self.0
    }
}

impl fmt::Display for Pseudonym {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        for byte in self.0 {
            write!(formatter, "{byte:02x}")?;
        }
        Ok(())
    }
}

impl fmt::Debug for Pseudonym {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, formatter)
    }
}

#[cfg(test)]
#[path = "pseudonym.test.rs"]
mod tests;
