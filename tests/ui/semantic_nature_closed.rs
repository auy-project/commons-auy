// invariant: semantic.nature_closed
// expected: `Amount` não existe; grandeza monetária é `Money`
use commons_auy::semantic::Nature;

fn main() {
    let _nature = Nature::Amount;
}
