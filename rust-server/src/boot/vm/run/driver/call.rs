use super::node::{Call, Frame, Kind, Node, Step};
use wasmi::{Error, ResumableCall, ResumableCallHostTrap, Store, Val};

pub(super) fn call_in<T: crate::boot::vm::state::HasPending>(
    call: &mut Call,
    store: &mut Store<T>,
) -> Step {
    match call
        .func
        .call_resumable(&mut *store, &call.args, &mut call.outputs)
    {
        Ok(ResumableCall::Finished) => Step::Finished(call.outputs.clone()),
        Ok(ResumableCall::HostTrap(handle)) => {
            suspend(call.frame, handle, store, &mut call.outputs)
        }
        Ok(ResumableCall::OutOfFuel(_)) => Step::Failed(Error::new("unexpected out of fuel")),
        Err(error) => Step::Failed(error),
    }
}

fn suspend<T: crate::boot::vm::state::HasPending>(
    frame: Frame,
    handle: ResumableCallHostTrap,
    store: &mut Store<T>,
    outputs: &mut Vec<Val>,
) -> Step {
    match store.data_mut().take_pending() {
        Some(pending) => Step::Suspended(
            Box::new(Node {
                frame,
                handle,
                kind: Kind::Eval,
                outputs: core::mem::take(outputs),
                child: None,
            }),
            Box::new(pending),
        ),
        None => Step::Failed(handle.into_host_error()),
    }
}
