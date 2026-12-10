use super::node::{Call, Frame, Node, Task};
use wasmi::Val;

impl super::Driver<'_> {
    pub(super) fn begin_call(&mut self, node: Node, args: Vec<Val>) -> Task {
        let Frame::Child(index) = node.frame else {
            return Task::Resume(node, vec![]);
        };
        let Some(func) = self.children[index].data().func else {
            return Task::Resume(node, vec![]);
        };
        let results = func.ty(&self.root).results().len();
        let outputs = (0..results).map(|_| Val::I32(0)).collect();
        self.stack.push(node);
        Task::Run(Call {
            frame: Frame::Root,
            func,
            args,
            outputs,
        })
    }
}
