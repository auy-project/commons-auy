#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Nó: validação dos campos e regra de mídia.

use alloc::vec::Vec;

use crate::semantic::alternative::{Alternative, AlternativeKind, Media};
use crate::semantic::error::{Error, Field};
use crate::semantic::lang::Lang;
use crate::semantic::nature::Nature;
use crate::semantic::node::{SemanticNode, SemanticNodeInput};

fn lang() -> Result<Lang, Error> {
    Lang::try_new("pt-BR").map_err(|reason| Error::InvalidField {
        field: Field::Lang,
        reason,
    })
}

fn node(
    id: &'static str,
    name: &'static str,
    lang_tag: &'static str,
    alternative: Vec<Alternative>,
) -> Result<SemanticNode, Error> {
    SemanticNode::try_new(SemanticNodeInput {
        id: id.into(),
        name: name.into(),
        nature: Nature::Media,
        value: "mídia".into(),
        lang: lang_tag.into(),
        status: None,
        alternative,
    })
}

#[test]
fn accepts_complete_node() -> Result<(), Error> {
    let alternative = Alternative::try_new(
        Media::Image,
        AlternativeKind::Description,
        "Foto da nota",
        lang()?,
    )?;
    let node = node(
        "issue_invoice.total",
        "Valor total",
        "pt-BR",
        alloc::vec![alternative],
    )?;
    assert_eq!(node.id().as_str(), "issue_invoice.total");
    assert_eq!(node.name(), "Valor total");
    assert_eq!(node.lang().as_str(), "pt-BR");
    assert_eq!(node.alternatives().len(), 1);
    Ok(())
}

#[test]
fn rejects_invalid_id() {
    for id in ["Upper", "1id", "", "id com espaço"] {
        let result = node(id, "nome", "pt-BR", Vec::new());
        assert!(result.is_err(), "aceitou {id:?}");
    }
}

#[test]
fn rejects_invalid_name_and_lang() {
    assert!(node("a.b", "", "pt-BR", Vec::new()).is_err());
    assert!(node("a.b", "li\nnha", "pt-BR", Vec::new()).is_err());
    assert!(node("a.b", "nome", "pt_BR", Vec::new()).is_err());
}

#[test]
fn media_requires_alternative() {
    let result = node("a.media", "Imagem", "pt-BR", Vec::new());
    assert!(matches!(result, Err(Error::MissingAlternative)));
}

#[test]
fn alternative_text_is_one_line() {
    let Ok(lang) = lang() else {
        return;
    };
    assert!(
        Alternative::try_new(Media::Audio, AlternativeKind::Transcript, "li\nnha", lang).is_err()
    );
}
