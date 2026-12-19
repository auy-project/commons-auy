#![allow(
    clippy::missing_errors_doc,
    clippy::missing_panics_doc,
    reason = "teste: a falha é do assert; o contrato documentado é o do código de produção"
)]

//! Validação de código: formato fechado e limites.

use crate::diagnostic::Error;
use crate::diagnostic::code::Code;

/// Sessenta e cinco bytes: acima do limite, sem precisar de alocação em teste.
const LONG: &str = concat!(
    "aaaaaaaaaa",
    "aaaaaaaaaa",
    "aaaaaaaaaa",
    "aaaaaaaaaa",
    "aaaaaaaaaa",
    "aaaaaaaaaa",
    "aaaaaaaaaa",
);

#[test]
fn accepts_domain_fact_codes() -> Result<(), Error> {
    for value in [
        "asset.missing",
        "route.unmatched.operation",
        "diagnostic.invalid_code",
        "a",
        "a1.b_2",
    ] {
        let code = Code::try_new(value)?;
        assert_eq!(code.as_str(), value);
    }
    Ok(())
}

#[test]
fn rejects_invalid_codes() {
    for value in [
        "",
        "Asset.Missing",
        ".asset",
        "asset.",
        "asset..missing",
        "asset missing",
        "1asset",
        "_asset",
        "asset\nmissing",
        LONG,
    ] {
        assert!(Code::try_new(value).is_err(), "aceitou {value:?}");
    }
}
