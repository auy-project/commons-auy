// invariant: diagnostic.code_closed
// expected: `&str` não vira `Code` sem validação; o campo é privado
use diagnostic_auy::Code;

fn main() {
    let _code: Code = "asset.missing";
}
