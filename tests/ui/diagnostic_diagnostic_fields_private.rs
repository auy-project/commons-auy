// invariant: diagnostic.contract_fields
// expected: campos do envelope são privados; a leitura passa pelos acessores
use commons_auy::diagnostic::Diagnostic;

fn main() {
    let read = |diagnostic: Diagnostic| diagnostic.code;
    let _ = read;
}
