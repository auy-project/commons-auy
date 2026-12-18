// invariant: semantic.lang_bcp47
// expected: `Lang` não é `&str`; a etiqueta é validada
use semantic_auy::Lang;

fn main() {
    let _lang: Lang = "pt-BR";
}
