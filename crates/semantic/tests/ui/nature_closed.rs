// invariant: semantic.nature_closed
// expected: `Amount` não existe; grandeza monetária é `Money`
use semantic_auy::Nature;

fn main() {
    let _nature = Nature::Amount;
}
