use super::node::{Call, Frame, Step, Task};
use wasmi::{Error, Func, Val};

impl super::Driver<'_> {
    pub fn run(
        &mut self,
        func: Func,
        args: Vec<Val>,
        outputs: Vec<Val>,
    ) -> Result<Vec<Val>, Error> {
        let mut task = Task::Run(Call {
            frame: Frame::Root,
            func,
            args,
            outputs,
        });
        loop {
            let step = match task {
                Task::Run(mut call) => self.call(&mut call),
                Task::Resume(node, inputs) => self.resume(node, inputs),
                Task::Done(values) => return Ok(values),
                Task::Raise(error) => return Err(error),
            };
            task = match step {
                Step::Finished(values) => self.deliver(values),
                Step::Suspended(node, pending) => self.begin(*node, *pending),
                Step::Failed(error) => self.unwind(error),
            };
        }
    }
}
