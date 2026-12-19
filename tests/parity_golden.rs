//! Harness dev-only de golden: compara bytes e prova o sidecar derivado.
//!
//! Golden e sidecar nunca são editados à mão: `tools/golden.sh --bless` os gera a partir da
//! fixture versionada. Nenhum destes arquivos entra no `.crate` publicado.

#![allow(
    clippy::expect_used,
    clippy::missing_panics_doc,
    clippy::disallowed_methods,
    clippy::print_stdout,
    reason = "harness de teste: bless explícito e asserção quebrada são a prova"
)]

use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::PathBuf;

use commons_auy::parity::{ParityOutcome, ParityReport, first_difference};
use sha2::Digest as _;
use sha2::Sha256;

const SOURCE: &str = "tests/fixtures/parity-sample.txt";

fn crate_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
}

fn fingerprint(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut text = String::with_capacity(64);
    for byte in digest {
        write!(&mut text, "{byte:02x}").expect("String aceita escrita");
    }
    text
}

fn bless(bytes: &[u8]) {
    let root = crate_root();
    let directory = root.join("golden/parity");
    fs::create_dir_all(&directory).expect("cria diretório de golden");
    fs::write(directory.join("sample.txt"), bytes).expect("escreve golden");
    let sidecar = format!(
        "{{\"source\":\"{SOURCE}\",\"digest\":\"{}\"}}\n",
        fingerprint(bytes)
    );
    fs::write(directory.join("sample.txt.sidecar.json"), sidecar).expect("escreve sidecar");
}

#[test]
fn golden_matches_fixture() {
    let actual = fs::read(crate_root().join(SOURCE)).expect("fixture versionada");
    if env::var_os("AUY_BLESS").is_some() {
        bless(&actual);
        return;
    }
    let expected = fs::read(crate_root().join("golden/parity/sample.txt"))
        .expect("golden gerado por tools/golden.sh --bless");
    let report = ParityReport::compare_bytes(&expected, &actual);
    assert_eq!(
        report.outcome(),
        ParityOutcome::Equal,
        "primeira diferença: {:?}",
        first_difference(&expected, &actual)
    );
}

#[test]
fn sidecar_digest_matches_golden() {
    let golden = fs::read(crate_root().join("golden/parity/sample.txt"))
        .expect("golden gerado por tools/golden.sh --bless");
    let sidecar = fs::read_to_string(crate_root().join("golden/parity/sample.txt.sidecar.json"))
        .expect("sidecar gerado por tools/golden.sh --bless");
    let digest = fingerprint(&golden);
    assert!(sidecar.contains(&format!("\"digest\":\"{digest}\"")));
    assert!(sidecar.contains(SOURCE));
}
