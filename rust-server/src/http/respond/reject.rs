use super::{StatusCode, term};

pub(super) fn rejected(t: &term::Term) -> Option<StatusCode> {
    term::get(t).map(|e| match e.kind() {
        std::io::ErrorKind::BrokenPipe => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    })
}
