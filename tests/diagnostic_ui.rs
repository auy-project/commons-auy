//! Garantias de compilação: o que o tipo impede não vira teste de runtime.

#![allow(
    clippy::missing_panics_doc,
    reason = "harness de teste: a falha é do trybuild; não há contrato de produção"
)]

#[test]
fn contract_rejects_misuse() {
    let cases = trybuild::TestCases::new();
    cases.compile_fail("tests/ui/diagnostic_code_from_str.rs");
    cases.compile_fail("tests/ui/diagnostic_diagnostic_fields_private.rs");
    cases.compile_fail("tests/ui/diagnostic_error_non_exhaustive.rs");
    cases.compile_fail("tests/ui/diagnostic_hint_from_str.rs");
    if cfg!(feature = "diag-macro") {
        cases.compile_fail("tests/ui/diagnostic_diag_compile_error.rs");
    }
}
