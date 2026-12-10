mod begin;
mod begin_call;
mod begin_eval;
mod call;
mod dispatch;
mod exec;
mod node;
mod resolve;
mod resume;

use node::Node;
use wasmi::Store;

/// Heap continuation machine for wasm calls that suspend at host boundaries.
pub struct Driver<'k> {
    // Handles drop before the stores they belong to.
    pub(super) stack: Vec<Node>,
    pub(super) children: Vec<Store<crate::boot::vm::host::eval::link::Child>>,
    pub(super) root: Store<crate::boot::vm::state::Vm>,
    pub(super) root_instance: wasmi::Instance,
    pub(super) kernel: &'k crate::boot::Kernel,
}

impl<'k> Driver<'k> {
    pub fn new(
        kernel: &'k crate::boot::Kernel,
        root: Store<crate::boot::vm::state::Vm>,
        root_instance: wasmi::Instance,
    ) -> Self {
        Self {
            stack: Vec::new(),
            children: Vec::new(),
            root,
            root_instance,
            kernel,
        }
    }
}
