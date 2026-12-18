//! Vocabulário fechado de agente: token estável e derivação de fragmento.

/// Parte nomeada da interface de agente.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AgentFragment {
    /// Transcrição de mensagens.
    Transcript,
    /// Cartão de ferramenta com estado.
    ToolCard,
    /// Confirmação pendente.
    Confirmation,
    /// Citação de fonte.
    Citation,
    /// Recibo de execução.
    Receipt,
}

impl AgentFragment {
    /// Todas as partes, na ordem declarada.
    pub const ALL: [Self; 5] = [
        Self::Transcript,
        Self::ToolCard,
        Self::Confirmation,
        Self::Citation,
        Self::Receipt,
    ];

    /// Token estável.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Transcript => "transcript",
            Self::ToolCard => "tool-card",
            Self::Confirmation => "confirmation",
            Self::Citation => "citation",
            Self::Receipt => "receipt",
        }
    }
}

/// Evento do adaptador que pede regeneração de uma parte.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AgentStreamEvent {
    /// Chegou texto estável.
    Text,
    /// Ferramenta mudou de estado.
    Tool,
    /// O adaptador pediu confirmação humana.
    InterruptRequested,
    /// A execução terminou.
    RunFinished,
}

impl AgentStreamEvent {
    /// Todos os eventos, na ordem declarada.
    pub const ALL: [Self; 4] = [
        Self::Text,
        Self::Tool,
        Self::InterruptRequested,
        Self::RunFinished,
    ];

    /// A parte determinística a regenerar.
    #[must_use]
    pub const fn fragment(self) -> AgentFragment {
        match self {
            Self::Text => AgentFragment::Transcript,
            Self::Tool => AgentFragment::ToolCard,
            Self::InterruptRequested => AgentFragment::Confirmation,
            Self::RunFinished => AgentFragment::Receipt,
        }
    }
}

/// Quem produziu a mensagem na transcrição.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AgentSpeaker {
    /// O agente.
    Agent,
    /// A pessoa.
    User,
}

impl AgentSpeaker {
    /// Token estável.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Agent => "agent",
            Self::User => "user",
        }
    }
}

/// Estado de domínio de um cartão de ferramenta.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AgentToolState {
    /// Proposta ainda não executada.
    Proposed,
    /// Execução em curso.
    Running,
    /// Aguardando decisão humana.
    AwaitingConfirmation,
    /// Resultado disponível.
    Succeeded,
    /// Falha com motivo no cartão.
    Failed,
}

impl AgentToolState {
    /// Todos os estados, na ordem declarada.
    pub const ALL: [Self; 5] = [
        Self::Proposed,
        Self::Running,
        Self::AwaitingConfirmation,
        Self::Succeeded,
        Self::Failed,
    ];

    /// Token estável.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Proposed => "proposed",
            Self::Running => "running",
            Self::AwaitingConfirmation => "awaiting-confirmation",
            Self::Succeeded => "succeeded",
            Self::Failed => "failed",
        }
    }
}

/// Decisão da pessoa sobre a confirmação.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConfirmationDecision {
    /// Aceitar o efeito nomeado.
    Accept,
    /// Recusar sem efeito.
    Reject,
}

impl ConfirmationDecision {
    /// O valor enviado pelo formulário.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Accept => "accept",
            Self::Reject => "reject",
        }
    }
}

/// Resultado devolvido pelo caso de uso.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ConfirmationOutcome {
    /// Efeito aplicado pelo destino.
    Applied,
    /// Recusado pela pessoa.
    Rejected,
    /// Prazo vencido sem decisão.
    Expired,
}

impl ConfirmationOutcome {
    /// Token estável.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Applied => "applied",
            Self::Rejected => "rejected",
            Self::Expired => "expired",
        }
    }
}
