mod json;
mod ty;
mod wire;

pub use json::{from_discovery, from_version, to_list};
pub use wire::{decode, encode, fill, frame_len};

/// Ordered integer parameter and result types: `i` = i32, `l` = i64.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Signature {
    params: String,
    results: String,
}

impl Signature {
    pub fn new(params: &str, results: &str) -> Result<Self, String> {
        if !ty::valid(params) || !ty::valid(results) {
            return Err("invalid integer signature".into());
        }
        wire::frame_len(params)?;
        wire::frame_len(results)?;
        Ok(Self {
            params: params.into(),
            results: results.into(),
        })
    }

    pub fn params(&self) -> &str {
        &self.params
    }

    pub fn results(&self) -> &str {
        &self.results
    }

    /// Converts the signature into the engine's function type.
    ///
    /// The engine represents each of the parameter and result counts as a
    /// `u16` and panics when either does not fit. The wire ABI keeps its
    /// `u32` counts, so only this engine conversion is checked.
    pub fn func_type(&self, _engine: &wasmi::Engine) -> Result<wasmi::FuncType, String> {
        ty::engine_count(&self.params, "parameters")?;
        ty::engine_count(&self.results, "results")?;
        Ok(wasmi::FuncType::new(
            ty::values(&self.params),
            ty::values(&self.results),
        ))
    }

    pub fn matches(&self, actual: &wasmi::FuncType) -> bool {
        let actual_params: String = actual.params().iter().map(|v| ty::letter(*v)).collect();
        let actual_results: String = actual.results().iter().map(|v| ty::letter(*v)).collect();
        actual_params == self.params && actual_results == self.results
    }
}
