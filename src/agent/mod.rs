//! Vocabulário de agente: os conjuntos fechados que html, template e router compartilham.
//!
//! **O que garante:** fragmentos, eventos de stream, estados de ferramenta e decisões de
//! confirmação são enums fechados com token estável; todo evento nomeia um fragmento; ids de
//! confirmação e de ferramenta só existem validados.
//!
//! **O que não garante:** que o adaptador autentique a pessoa, que o destino aplique o efeito
//! confirmado, nem que a tela renderize o estado. O vocabulário é dado tipado; autorização é do
//! destino e renderização é da view.
//!
//! ```
//! use commons_auy::agent::{AgentStreamEvent, ConfirmationDecision};
//!
//! assert_eq!(
//!     AgentStreamEvent::InterruptRequested.fragment().as_str(),
//!     "confirmation"
//! );
//! assert_eq!(ConfirmationDecision::Accept.as_str(), "accept");
//! ```

mod confirmation_id;
mod error;
mod tool_id;
mod vocabulary;

pub use confirmation_id::ConfirmationId;
pub use error::{Error, IdReason};
pub use tool_id::ToolId;
pub use vocabulary::{
    AgentFragment, AgentSpeaker, AgentStreamEvent, AgentToolState, ConfirmationDecision,
    ConfirmationOutcome,
};
