pub fn module(engine: &wasmi::Engine, code: &[u8]) -> Result<wasmi::Module, &'static str> {
    wasmi::Module::new(engine, code).map_err(|_| "invalid")
}
