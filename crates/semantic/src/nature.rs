//! Natureza do valor: o papel determinável por programa, do conjunto fechado do MAIA.

/// Papel de um nó com significado.
///
/// O conjunto é o do MAIA 06 §3. `Amount` não existe: grandeza monetária é `Money`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Nature {
    /// Texto livre já redigido.
    Text,
    /// Grandeza monetária.
    Money,
    /// Data.
    Date,
    /// Hora.
    Time,
    /// Duração.
    Duration,
    /// Percentual.
    Percentage,
    /// Identificador estável.
    Identifier,
    /// Quantidade.
    Quantity,
    /// Verdadeiro ou falso.
    Boolean,
    /// Escolha de um conjunto declarado.
    Enum,
    /// Estado observável.
    Status,
    /// Ação nomeada.
    Action,
    /// Ligação.
    Link,
    /// Mídia com alternativa obrigatória.
    Media,
    /// Agrupamento de nós.
    Group,
}

impl Nature {
    /// Todas as naturezas, na ordem canônica.
    pub const ALL: [Self; 15] = [
        Self::Text,
        Self::Money,
        Self::Date,
        Self::Time,
        Self::Duration,
        Self::Percentage,
        Self::Identifier,
        Self::Quantity,
        Self::Boolean,
        Self::Enum,
        Self::Status,
        Self::Action,
        Self::Link,
        Self::Media,
        Self::Group,
    ];

    /// Token estável.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Text => "text",
            Self::Money => "money",
            Self::Date => "date",
            Self::Time => "time",
            Self::Duration => "duration",
            Self::Percentage => "percentage",
            Self::Identifier => "identifier",
            Self::Quantity => "quantity",
            Self::Boolean => "boolean",
            Self::Enum => "enum",
            Self::Status => "status",
            Self::Action => "action",
            Self::Link => "link",
            Self::Media => "media",
            Self::Group => "group",
        }
    }
}
