// invariant: semantic.lang_bcp47
// expected: `Lang` não é `&str`; a etiqueta é validada
use commons_auy::semantic::Lang;

fn main() {
    let _lang: Lang = "pt-BR";
}
