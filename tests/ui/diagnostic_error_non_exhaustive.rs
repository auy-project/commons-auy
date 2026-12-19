// invariant: diagnostic.error_non_exhaustive
// expected: `Error` é `#[non_exhaustive]`; match externo sem `_` não compila
use commons_auy::diagnostic::Error;

fn describe(error: Error) -> &'static str {
    match error {
        Error::InvalidCode { .. } => "code",
        Error::InvalidHint(_) => "hint",
        Error::InvalidReproduce(_) => "reproduce",
        Error::InvalidMessage(_) => "message",
    }
}

fn main() {
    let _ = describe;
}
