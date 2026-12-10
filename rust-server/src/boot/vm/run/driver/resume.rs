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
    match handle.resume(&mut *store, &inputs, &mut outputs) {
        Ok(ResumableCall::Finished) => Step::Finished(outputs),
        Ok(ResumableCall::HostTrap(handle)) => match store.data_mut().take_pending() {
            Some(pending) => Step::Suspended(
                Box::new(Node {
                    frame,
                    handle,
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
