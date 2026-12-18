//! Estado observável do nó: enum fechado e transições declaradas.

/// Estado observável de um `SemanticNode`.
///
/// O conjunto é o do MAIA 06 §3. Estados de domínio (`issued`, `cancelled`) e de AST
/// (`sealed`, `draft`) não pertencem a este enum.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Status {
    /// Sem operação em curso.
    Idle,
    /// Gravando.
    Saving,
    /// Gravado.
    Saved,
    /// Indisponível.
    Disabled,
    /// Falhou; o motivo acompanha o nó.
    Error,
    /// Bloqueado por política de destino.
    Locked,
    /// Prestes a expirar.
    Expiring,
    /// Expirado.
    Expired,
    /// Há caminho de recuperação.
    RecoveryAvailable,
    /// Sessão encerrada.
    LoggedOut,
}

impl Status {
    /// Todos os estados, na ordem canônica.
    pub const ALL: [Self; 10] = [
        Self::Idle,
        Self::Saving,
        Self::Saved,
        Self::Disabled,
        Self::Error,
        Self::Locked,
        Self::Expiring,
        Self::Expired,
        Self::RecoveryAvailable,
        Self::LoggedOut,
    ];

    /// Token estável.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Idle => "idle",
            Self::Saving => "saving",
            Self::Saved => "saved",
            Self::Disabled => "disabled",
            Self::Error => "error",
            Self::Locked => "locked",
            Self::Expiring => "expiring",
            Self::Expired => "expired",
            Self::RecoveryAvailable => "recovery-available",
            Self::LoggedOut => "logged-out",
        }
    }

    /// A transição é declarada no contrato.
    ///
    /// Só existem as arestas do MAIA 06 §3: `idle → saving → saved`, `saving → error` e
    /// `saved → locked` (por política de destino). Qualquer outra transição, inclusive a
    /// identidade, é recusada até ser declarada.
    #[must_use]
    pub const fn can_transition_to(self, next: Self) -> bool {
        matches!(
            (self, next),
            (Self::Idle, Self::Saving)
                | (Self::Saving, Self::Saved | Self::Error)
                | (Self::Saved, Self::Locked)
        )
    }
}
