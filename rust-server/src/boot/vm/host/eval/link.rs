use wasmi::{Caller, Error, Extern, Func, FuncType, Store, Val};

/// Data of a child store created by one `eval` call.
///
/// It owns no borrow of the parent store: the continuation driver keeps every
/// store alive on the heap and re-enters the parent only while this store is
/// suspended.
pub struct Child {
    pub func: Option<Func>,
    pub pending: Option<crate::boot::vm::state::Pending>,
}

impl crate::boot::vm::state::HasPending for Child {
    fn take_pending(&mut self) -> Option<crate::boot::vm::state::Pending> {
        self.pending.take()
    }
}

/// The single supplied function is the child's only import.
pub fn imports(store: &mut Store<Child>, binding: Option<FuncType>) -> Vec<Extern> {
    let Some(ty) = binding else {
        return vec![];
    };
    let f = Func::new(store, ty, |mut c: Caller<'_, Child>, args: &[Val], _| {
        c.data_mut().pending = Some(crate::boot::vm::state::Pending::Call {
            args: args.to_vec(),
        });
        Err(Error::new(super::SUSPEND))
    });
    vec![f.into()]
}
