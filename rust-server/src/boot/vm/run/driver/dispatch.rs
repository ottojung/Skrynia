use super::node::{Call, Frame, Node, Step};
use wasmi::Val;

impl super::Driver<'_> {
    pub(super) fn call(&mut self, call: &mut Call) -> Step {
        match call.frame {
            Frame::Root => super::call::call_in(call, &mut self.root, Some(self.root_instance)),
            Frame::Child(index) => super::call::call_in(call, &mut self.children[index], None),
        }
    }

    pub(super) fn resume(&mut self, node: Node, inputs: Vec<Val>) -> Step {
        match node.frame {
            Frame::Root => super::resume::resume_in(node, &mut self.root, inputs),
            Frame::Child(index) => {
                super::resume::resume_in(node, &mut self.children[index], inputs)
            }
        }
    }
}
