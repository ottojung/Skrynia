use super::node::{Kind, Node, Task};

impl super::Driver<'_> {
    pub(super) fn begin(
        &mut self,
        mut node: Node,
        pending: crate::boot::vm::state::Pending,
    ) -> Task {
        match pending {
            crate::boot::vm::state::Pending::Eval {
                module,
                binding,
                func,
                exported_start,
            } => {
                node.kind = Kind::Eval;
                self.begin_eval(node, module, binding, func, exported_start)
            }
            crate::boot::vm::state::Pending::Call { args } => {
                node.kind = Kind::Call;
                self.begin_call(node, args)
            }
        }
    }
}
