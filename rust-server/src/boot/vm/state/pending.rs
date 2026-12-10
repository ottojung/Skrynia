use wasmi::{Func, FuncType, Module, Val};

/// Work requested by a host function that suspended its wasm call.
///
/// Wasmi's resumable calls return the suspended continuation to the driver,
/// which satisfies the request and resumes the host function with its results.
pub enum Pending {
    Eval {
        module: Module,
        binding: Option<FuncType>,
        func: Option<Func>,
        exported_start: bool,
    },
    Call {
        args: Vec<Val>,
    },
}

/// Store data that can hand its pending request to the continuation driver.
pub trait HasPending {
    fn take_pending(&mut self) -> Option<Pending>;
}
