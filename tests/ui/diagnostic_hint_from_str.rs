// invariant: diagnostic.text_validated
// expected: `Hint` não é `&str`; a construção passa por `try_new`
use commons_auy::diagnostic::Hint;

fn main() {
    let _hint: Hint = "Corrija a entrada.";
}
