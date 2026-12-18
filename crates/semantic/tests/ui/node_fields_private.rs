// invariant: semantic.contract_fields
// expected: campos do nó são privados; a leitura passa pelos acessores
use semantic_auy::SemanticNode;

fn main() {
    let read = |node: SemanticNode| node.name;
    let _ = read;
}
