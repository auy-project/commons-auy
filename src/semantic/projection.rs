//! Projeções derivadas: registro exaustivo sobre o nó.
//!
//! Cada `ProjectionKind` tem um braço no `match`; um kind novo sem projetor não compila.
//! As projeções são determinísticas: mesma entrada, mesmos bytes, sem relógio, ambiente ou
//! locale.

use alloc::format;
use alloc::string::String;

use crate::semantic::node::SemanticNode;
use crate::semantic::status::Status;
use telemetry_auy::auy_trace;

/// Tipos de projeção do MAIA 06 §4.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ProjectionKind {
    /// O próprio nó: base obrigatória.
    Semantic,
    /// Contrato de dados derivado de `semantic`.
    Json,
    /// Resumo determinístico.
    Summary,
    /// Evidência com política selada.
    Trace,
    /// Escalar ou nulo, sem PII.
    Telemetry,
    /// Superfície visual.
    Visual,
    /// Superfície de voz.
    Voice,
    /// Superfície de linha de comando.
    Cli,
}

impl ProjectionKind {
    /// Todos os tipos, na ordem canônica.
    pub const ALL: [Self; 8] = [
        Self::Semantic,
        Self::Json,
        Self::Summary,
        Self::Trace,
        Self::Telemetry,
        Self::Visual,
        Self::Voice,
        Self::Cli,
    ];

    /// Token estável.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Semantic => "semantic",
            Self::Json => "json",
            Self::Summary => "summary",
            Self::Trace => "trace",
            Self::Telemetry => "telemetry",
            Self::Visual => "visual",
            Self::Voice => "voice",
            Self::Cli => "cli",
        }
    }

    /// Projeta o nó neste tipo.
    #[must_use]
    pub fn project(self, node: &SemanticNode) -> Projection<'_> {
        auy_trace!(public, "semantic", "semantic.projection.project", {
            match self {
                Self::Semantic => Projection::Semantic(node),
                Self::Json => Projection::Json(json(node)),
                Self::Summary => Projection::Summary(format!(
                    "{}; nature={}; value={}; lang={}",
                    node.name(),
                    node.nature().as_str(),
                    node.value(),
                    node.lang().as_str()
                )),
                Self::Trace => {
                    Projection::Trace(format!("{} status={}", node.id(), status_token(node)))
                }
                Self::Telemetry => Projection::Telemetry(node.status().map(Status::as_str)),
                Self::Visual => Projection::Visual(format!("{}: {}", node.name(), node.value())),
                Self::Voice => {
                    Projection::Voice(format!("{}; status={}", node.name(), status_token(node)))
                }
                Self::Cli => Projection::Cli(format!(
                    "{} name={} nature={} value={} lang={} status={}",
                    node.id(),
                    node.name(),
                    node.nature().as_str(),
                    node.value(),
                    node.lang().as_str(),
                    status_token(node)
                )),
            }
        })
    }
}

/// Saída de uma projeção.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Projection<'a> {
    /// O nó, sem cópia.
    Semantic(&'a SemanticNode),
    /// Objeto JSON canônico.
    Json(String),
    /// Resumo determinístico.
    Summary(String),
    /// Linha de rastreio.
    Trace(String),
    /// Escalar fechado ou nulo.
    Telemetry(Option<&'static str>),
    /// Linha visual.
    Visual(String),
    /// Linha de voz.
    Voice(String),
    /// Linha de CLI.
    Cli(String),
}

const fn status_token(node: &SemanticNode) -> &'static str {
    match node.status() {
        Some(status) => status.as_str(),
        None => "none",
    }
}

/// Objeto JSON com campos na ordem do contrato.
fn json(node: &SemanticNode) -> String {
    auy_trace!(internal, "semantic", "semantic.projection.json", {
        let mut writer = JsonWriter::new();
        writer.field("id", node.id().as_str());
        writer.field("name", node.name());
        writer.field("nature", node.nature().as_str());
        writer.field("value", node.value());
        writer.field("lang", node.lang().as_str());
        if let Some(status) = node.status() {
            writer.field("status", status.as_str());
        }
        writer.open_array("alternative");
        for alternative in node.alternatives() {
            let mut entry = JsonWriter::new();
            entry.field("media", alternative.media().as_str());
            entry.field("kind", alternative.kind().as_str());
            entry.field("text", alternative.text());
            entry.field("lang", alternative.lang().as_str());
            writer.entry(&entry.finish());
        }
        writer.close_array();
        writer.finish()
    })
}

/// Escritor mínimo de objeto JSON: vírgula é estado, não parâmetro.
struct JsonWriter {
    out: String,
    first: bool,
}

impl JsonWriter {
    fn new() -> Self {
        Self {
            out: String::from("{"),
            first: true,
        }
    }

    fn field(&mut self, key: &str, value: &str) {
        if !self.first {
            self.out.push(',');
        }
        self.first = false;
        self.out.push('"');
        escape(&mut self.out, key);
        self.out.push_str("\":\"");
        escape(&mut self.out, value);
        self.out.push('"');
    }

    fn open_array(&mut self, key: &str) {
        if !self.first {
            self.out.push(',');
        }
        self.first = false;
        self.out.push('"');
        escape(&mut self.out, key);
        self.out.push_str("\":[");
    }

    fn entry(&mut self, value: &str) {
        if !self.out.ends_with('[') {
            self.out.push(',');
        }
        self.out.push_str(value);
    }

    fn close_array(&mut self) {
        self.out.push(']');
    }

    fn finish(mut self) -> String {
        self.out.push('}');
        self.out
    }
}

fn escape(out: &mut String, value: &str) {
    for character in value.chars() {
        match character {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            other => out.push(other),
        }
    }
}

#[cfg(test)]
#[path = "projection.test.rs"]
mod tests;
