use wasmi::{Error, Func, ResumableCallHostTrap, Val};

#[derive(Clone, Copy)]
pub enum Frame {
    Root,
    Child(usize),
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Kind {
    Eval,
    Call,
}

pub struct Node {
    pub frame: Frame,
    pub handle: Option<ResumableCallHostTrap>,
    pub kind: Kind,
    pub outputs: Vec<Val>,
    pub child: Option<usize>,
}

pub struct Call {
    pub frame: Frame,
    pub func: Func,
    pub args: Vec<Val>,
    pub outputs: Vec<Val>,
}

pub enum Step {
    Finished(Vec<Val>),
    Suspended(Box<Node>, Box<crate::boot::vm::state::Pending>),
    Failed(Error),
}

pub enum Task {
    Run(Call),
    Resume(Node, Vec<Val>),
    Done(Vec<Val>),
    Raise(Error),
}
