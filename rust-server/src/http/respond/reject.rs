use super::{StatusCode, term};

pub(super) fn rejected(t: &term::Term) -> Option<StatusCode> {
    term::get(t).map(|e| match e.kind() {
        std::io::ErrorKind::InvalidData => StatusCode::PAYLOAD_TOO_LARGE,
        std::io::ErrorKind::BrokenPipe | std::io::ErrorKind::TimedOut => StatusCode::BAD_REQUEST,
        _ => StatusCode::INTERNAL_SERVER_ERROR,
    })
}
