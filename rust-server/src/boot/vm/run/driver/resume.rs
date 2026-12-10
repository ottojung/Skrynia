use super::node::{Node, Step};
use wasmi::{ResumableCall, Store, Val};

pub(super) fn resume_in<T: crate::boot::vm::state::HasPending>(
    node: Node,
    store: &mut Store<T>,
    inputs: Vec<Val>,
) -> Step {
    let Node {
        frame,
        handle,
        kind,
        mut outputs,
        child,
    } = node;
    // A directly invoked imported host function has no suspended Wasm
    // frame: its scheduled result is the result of the whole call.
    let Some(handle) = handle else {
        return Step::Finished(inputs);
    };
    match handle.resume(&mut *store, &inputs, &mut outputs) {
        Ok(ResumableCall::Finished) => Step::Finished(outputs),
        Ok(ResumableCall::HostTrap(handle)) => match store.data_mut().take_pending() {
            Some(pending) => Step::Suspended(
                Box::new(Node {
                    frame,
                    handle: Some(handle),
                    kind,
                    outputs,
                    child,
                }),
                Box::new(pending),
            ),
            None => Step::Failed(handle.into_host_error()),
        },
        Ok(ResumableCall::OutOfFuel(_)) => {
            Step::Failed(wasmi::Error::new("unexpected out of fuel"))
        }
        Err(error) => Step::Failed(error),
    }
}
