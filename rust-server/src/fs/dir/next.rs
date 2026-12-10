use super::Entry;

#[derive(Debug)]
pub enum Next {
    Name(usize),
    End,
    Small,
}

// Length of the next entry name without consuming it. Reading ahead
// stores the actual host name in `pending`, so callers can size their
// destination by the real name length instead of a kernel scratch bound.
pub fn peek_len(e: &mut Entry) -> Result<Option<usize>, &'static str> {
    if e.pending.is_none() {
        e.pending = e.stream.next()?;
    }
    Ok(e.pending.as_ref().map(Vec::len))
}

pub fn next_entry(e: &mut Entry, dst: &mut [u8]) -> Result<Next, &'static str> {
    let len = match peek_len(e)? {
        Some(len) => len,
        None => return Ok(Next::End),
    };
    if dst.len() < len {
        return Ok(Next::Small);
    }
    let name = e.pending.take().expect("peek_len filled pending");
    dst[..len].copy_from_slice(&name);
    Ok(Next::Name(len))
}
