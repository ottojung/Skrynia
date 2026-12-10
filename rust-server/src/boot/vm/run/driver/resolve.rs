use super::node::{Kind, Task};
use wasmi::{Error, Val};

impl super::Driver<'_> {
    pub(super) fn deliver(&mut self, values: Vec<Val>) -> Task {
        let Some(node) = self.stack.pop() else {
            return Task::Done(values);
        };
        if node.kind == Kind::Eval
            && let Some(index) = node.child
        {
            self.children.truncate(index);
        }
        let inputs = match node.kind {
            Kind::Eval => vec![Val::I64(0)],
            Kind::Call => values,
        };
        Task::Resume(node, inputs)
    }
}

impl super::Driver<'_> {
    /// Abandons suspended calls until one can absorb the failure.
    ///
    /// An `eval` host call observes a failing child as status -5, exactly like
    /// the former recursive entry did; anything outside an eval is raised.
    pub(super) fn unwind(&mut self, error: Error) -> Task {
        while let Some(node) = self.stack.pop() {
            if node.kind == Kind::Eval {
                if let Some(index) = node.child {
                    self.children.truncate(index);
                }
                return Task::Resume(node, vec![Val::I64(-5)]);
            }
            drop(node.handle);
        }
        Task::Raise(error)
    }
}
