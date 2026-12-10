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
    /// The engine represents parameter and result counts as the Wasm binary
    /// `u32` counts and reports an error rather than panicking when a host
    /// signature exceeds that representation.
    pub fn func_type(&self, _engine: &wasmi::Engine) -> Result<wasmi::FuncType, String> {
        wasmi::FuncType::try_new(ty::values(&self.params), ty::values(&self.results))
            .map_err(|_| "signature exceeds the engine's u32 parameter or result count".into())
    }

    pub fn matches(&self, actual: &wasmi::FuncType) -> bool {
        let actual_params: String = actual.params().iter().map(|v| ty::letter(*v)).collect();
        let actual_results: String = actual.results().iter().map(|v| ty::letter(*v)).collect();
        actual_params == self.params && actual_results == self.results
    }
}
