#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Projeções: totalidade, determinismo e ausência de PII na telemetria.

use crate::semantic::alternative::{Alternative, AlternativeKind, Media};
use crate::semantic::error::{Error, Field, TextReason};
use crate::semantic::lang::Lang;
use crate::semantic::nature::Nature;
use crate::semantic::node::{SemanticNode, SemanticNodeInput};
use crate::semantic::projection::{Projection, ProjectionKind};
use crate::semantic::status::Status;

fn sample() -> Result<SemanticNode, Error> {
    let lang = Lang::try_new("pt-BR").map_err(|reason| Error::InvalidField {
        field: Field::Lang,
        reason,
    })?;
    let alternative = Alternative::try_new(
        Media::Image,
        AlternativeKind::Description,
        "Foto \"da\" nota",
        lang,
    )?;
    SemanticNode::try_new(SemanticNodeInput {
        id: "issue_invoice.total".into(),
        name: "Valor total".into(),
        nature: Nature::Money,
        value: "R$ 10,00".into(),
        lang: "pt-BR".into(),
        status: Some(Status::Saved),
        alternative: alloc::vec![alternative],
    })
}

#[test]
fn every_kind_projects() -> Result<(), Error> {
    let node = sample()?;
    for kind in ProjectionKind::ALL {
        match kind.project(&node) {
            Projection::Semantic(projected) => assert_eq!(projected, &node),
            Projection::Telemetry(value) => assert!(value.is_none_or(|token| !token.is_empty())),
            Projection::Json(text)
            | Projection::Summary(text)
            | Projection::Trace(text)
            | Projection::Visual(text)
            | Projection::Voice(text)
            | Projection::Cli(text) => assert!(!text.is_empty(), "{kind:?}"),
        }
    }
    Ok(())
}

#[test]
fn json_is_deterministic_and_escapes() -> Result<(), Error> {
    let node = sample()?;
    let first = json_of(&node)?;
    let second = json_of(&node)?;
    assert_eq!(first, second);
    assert!(first.contains("\\\"da\\\""));
    assert!(first.starts_with('{'));
    assert!(first.ends_with('}'));
    Ok(())
}

#[test]
fn telemetry_has_no_value() -> Result<(), Error> {
    let node = sample()?;
    match ProjectionKind::Telemetry.project(&node) {
        Projection::Telemetry(value) => {
            assert_eq!(value, Some("saved"));
            assert!(!value.is_some_and(|token| token.contains("R$")));
        }
        other => return Err(unexpected(&other)),
    }
    Ok(())
}

fn json_of(node: &SemanticNode) -> Result<String, Error> {
    match ProjectionKind::Json.project(node) {
        Projection::Json(text) => Ok(text),
        other => Err(unexpected(&other)),
    }
}

fn unexpected(other: &Projection<'_>) -> Error {
    assert!(
        matches!(other, Projection::Semantic(_)),
        "projeção inesperada"
    );
    Error::InvalidField {
        field: Field::Id,
        reason: TextReason::InvalidChar,
    }
}
