//! Nó semântico: uma verdade, projeções derivadas.
//!
//! **O que garante:** todo nó carrega `id`, `name`, `nature`, `value`, `lang` e,
//! opcionalmente, `status` e `alternative`; a natureza e o estado vêm de enums fechados
//! definidos pelo MAIA 06 §3; o registro de projeções é um `match` exaustivo, então um
//! `kind` novo sem projetor não compila.
//!
//! **O que não garante:** que o valor seja correto para o domínio, que a alternativa
//! descreva a mídia de fato, nem que uma projeção externa (visual, voz) seja percebida
//! pela pessoa. Prova forma e derivação, não experiência.
//!
//! ```
//! use commons_auy::semantic::{Nature, SemanticNode, SemanticNodeInput};
//!
//! let node = SemanticNode::try_new(SemanticNodeInput {
//!     id: "issue_invoice.total".into(),
//!     name: "Valor total".into(),
//!     nature: Nature::Money,
//!     value: "R$ 10,00".into(),
//!     lang: "pt-BR".into(),
//!     status: None,
//!     alternative: Vec::new(),
//! })?;
//! assert_eq!(node.nature(), Nature::Money);
//! # Ok::<(), commons_auy::semantic::Error>(())
//! ```

mod alternative;
mod error;
mod lang;
mod nature;
mod node;
mod projection;
mod status;

pub use alternative::{Alternative, AlternativeKind, Media};
pub use error::{Error, Field, TextReason};
pub use lang::Lang;
pub use nature::Nature;
pub use node::{NodeId, SemanticNode, SemanticNodeInput};
pub use projection::{Projection, ProjectionKind};
pub use status::Status;
