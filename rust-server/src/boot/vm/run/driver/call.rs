use super::node::{Call, Frame, Kind, Node, Step};
use wasmi::{Error, ResumableCall, ResumableCallHostTrap, Store, Val};

pub(super) fn call_in<T: crate::boot::vm::state::HasPending>(
    call: &mut Call,
    store: &mut Store<T>,
    instance: Option<wasmi::Instance>,
) -> Step {
    match call
        .func
        .call_resumable_in_instance(&mut *store, instance, &call.args, &mut call.outputs)
    {
        Ok(ResumableCall::Finished) => Step::Finished(call.outputs.clone()),
        Ok(ResumableCall::HostTrap(handle)) => {
            suspend(call.frame, Ok(handle), store, &mut call.outputs)
        }
        Ok(ResumableCall::OutOfFuel(_)) => Step::Failed(Error::new("unexpected out of fuel")),
        Err(error) => suspend(call.frame, Err(error), store, &mut call.outputs),
    }
}

pub(super) fn suspend<T: crate::boot::vm::state::HasPending>(
    frame: Frame,
    outcome: Result<ResumableCallHostTrap, Error>,
    store: &mut Store<T>,
    outputs: &mut Vec<Val>,
) -> Step {
    match store.data_mut().take_pending() {
        Some(pending) => Step::Suspended(
            Box::new(Node {
                frame,
                handle: outcome.ok(),
                kind: Kind::Eval,
                outputs: core::mem::take(outputs),
                child: None,
            }),
            Box::new(pending),
        ),
        None => Step::Failed(match outcome {
            Ok(handle) => handle.into_host_error(),
            Err(error) => error,
        }),
    }
}
