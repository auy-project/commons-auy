//! Classe de cache: o conjunto fechado que o adaptador traduz em `Cache-Control`.

use core::fmt;
use telemetry_auy::auy_trace;

/// Como a resposta pode ser guardada.
///
/// A ordem declarada é a ordem canônica de relatório: `Public`, `Private`, `NoStore`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum CacheClass {
    /// Compartilhável, mas revalidável por validador; nunca imutável por padrão.
    Public,
    /// Só no cliente; não é compartilhada entre usuários.
    Private,
    /// Não guarda em lugar nenhum.
    NoStore,
}

impl CacheClass {
    /// Todas as classes, na ordem declarada.
    pub const ALL: [Self; 3] = [Self::Public, Self::Private, Self::NoStore];

    /// Valor de `Cache-Control` derivado da classe.
    ///
    /// `Public` e `Private` usam `no-cache`, não `max-age`: guardar é permitido, usar sem
    /// revalidar não é. `NoStore` não permite revalidação.
    ///
    /// ```
    /// use commons_auy::cache::CacheClass;
    ///
    /// assert_eq!(CacheClass::Public.cache_control(), "public, no-cache");
    /// assert_eq!(CacheClass::NoStore.cache_control(), "no-store");
    /// ```
    #[must_use]
    pub fn cache_control(self) -> &'static str {
        auy_trace!(public, "cache", "cache.class.cache_control", {
            match self {
                Self::Public => "public, no-cache",
                Self::Private => "private, no-cache",
                Self::NoStore => "no-store",
            }
        })
    }

    /// `true` quando a resposta pode usar `304` com validador.
    #[must_use]
    pub fn allows_revalidation(self) -> bool {
        auy_trace!(public, "cache", "cache.class.allows_revalidation", {
            !matches!(self, Self::NoStore)
        })
    }
}

impl fmt::Display for CacheClass {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Public => formatter.write_str("public"),
            Self::Private => formatter.write_str("private"),
            Self::NoStore => formatter.write_str("no-store"),
        }
    }
}

#[cfg(test)]
#[path = "class.test.rs"]
mod tests;
