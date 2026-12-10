use super::node::{Call, Frame, Node, Task};
use wasmi::{FuncType, Module, Store, Val};

impl super::Driver<'_> {
    pub(super) fn begin_eval(
        &mut self,
        mut node: Node,
        module: Module,
        binding: Option<FuncType>,
        func: Option<wasmi::Func>,
        exported_start: bool,
    ) -> Task {
        let index = self.children.len();
        let mut store = Store::new(
            &self.kernel.engine,
            crate::boot::vm::host::eval::link::Child {
                func,
                pending: None,
            },
        );
        let imports = crate::boot::vm::host::eval::link::imports(&mut store, binding);
        let (instance, start) = match module.instantiate_without_start(&mut store, imports) {
            Ok(value) => value,
            Err(_) => return Task::Resume(node, vec![Val::I64(-5)]),
        };
        let entry = match start {
            Some(start) => Some(start),
            None if exported_start => instance.get_func(&store, "_start"),
            None => None,
        };
        let Some(entry) = entry else {
            return Task::Resume(node, vec![Val::I64(0)]);
        };
        node.child = Some(index);
        self.children.push(store);
        self.stack.push(node);
        Task::Run(Call {
            frame: Frame::Child(index),
            func: entry,
            args: vec![],
            outputs: vec![],
        })
    }
}
