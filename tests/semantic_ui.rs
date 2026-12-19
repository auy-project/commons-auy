//! Garantias de compilação: o que o tipo impede não vira teste de runtime.

#![allow(
    clippy::missing_panics_doc,
    reason = "harness de teste: a falha é do trybuild; não há contrato de produção"
)]

#[test]
fn contract_rejects_misuse() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/semantic_*.rs");
}
