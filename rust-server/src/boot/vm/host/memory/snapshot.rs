use wasmtime::Caller;

pub fn read(
    c: &mut Caller<'_, crate::boot::vm::state::Vm>,
    ptr: u64,
    len: u64,
) -> Result<Vec<u8>, i32> {
    let (memory, span) = super::buffer(c, ptr, len)?;
    // No kernel path-length bound: `buffer` already confines the span to
    // the caller's actual linear memory, and host path limits apply when
    // the snapshotted path is used. Allocation failure is a host failure.
    let mut bytes = Vec::new();
    bytes
        .try_reserve_exact(span.len())
        .map_err(|_| super::E_IO)?;
    bytes.extend_from_slice(&memory.data(&*c)[span]);
    Ok(bytes)
}
