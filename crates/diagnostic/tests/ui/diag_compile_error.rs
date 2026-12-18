//! O envelope renderizado em tempo de compilação é a garantia mais cedo possível.
//!
//! O erro abaixo é esperado: a macro existe para falhar.

use diagnostic_auy::diag_compile_error;

diag_compile_error!(
    "asset.missing",
    "Chave de asset ausente no manifesto.",
    "cargo test -p diagnostic-auy",
    "Declare a chave no manifesto."
);

fn main() {}
