use crate::{RawVal, ReadAs, RefType, TypedRawVal, ValType, WriteAs};

/// A raw reference value.
///
/// This is an opaque store-local handle payload in the host's `usize`
/// representation. Zero is reserved for the `null` reference.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[repr(transparent)]
pub struct RawRef {
    /// The underlying bits.
    bits: usize,
}

impl RawRef {
    /// Creates a new `null` [`RawRef`].
    pub fn null() -> Self {
        Self { bits: 0 }
    }

    /// Returns `true` if `self` is a `null` reference.
    pub fn is_null(self) -> bool {
        self.bits == 0
    }
}

impl From<usize> for RawRef {
    #[inline]
    fn from(bits: usize) -> Self {
        Self { bits }
    }
}

impl From<RawRef> for usize {
    #[inline]
    fn from(value: RawRef) -> Self {
        value.bits
    }
}

impl From<RawRef> for RawVal {
    #[inline]
    fn from(value: RawRef) -> Self {
        Self::from(value.bits as u64)
    }
}

impl From<RawVal> for RawRef {
    #[inline]
    fn from(value: RawVal) -> Self {
        Self::from(u64::from(value) as usize)
    }
}

impl ReadAs<RawRef> for RawVal {
    #[inline]
    fn read_as(&self) -> RawRef {
        RawRef::from(<Self as ReadAs<u64>>::read_as(self) as usize)
    }
}

impl WriteAs<RawRef> for RawVal {
    #[inline]
    fn write_as(&mut self, value: RawRef) {
        self.write_as(value.bits as u64)
    }
}

/// A raw typed reference value.
#[derive(Debug, Copy, Clone)]
pub struct TypedRawRef {
    /// The underlying raw reference value.
    raw: RawRef,
    /// The underlying reference type.
    ty: RefType,
}

impl TypedRawRef {
    /// Creates a new [`TypedRawRef`] from the given `raw` and `ty` components.
    pub fn new(raw: RawRef, ty: RefType) -> Self {
        Self { raw, ty }
    }

    /// Creates a new `null` [`TypedRawRef`] with the given type `ty`.
    pub fn null(ty: RefType) -> Self {
        Self {
            raw: RawRef::null(),
            ty,
        }
    }

    /// Returns the [`RawRef`] of `self`.
    pub fn raw(&self) -> RawRef {
        self.raw
    }

    /// Returns the [`RefType`] of `self`.
    pub fn ty(&self) -> RefType {
        self.ty
    }
}

impl From<TypedRawRef> for TypedRawVal {
    fn from(value: TypedRawRef) -> Self {
        let val = RawVal::from(value.raw());
        let ty = match value.ty() {
            RefType::Func => ValType::FuncRef,
            RefType::Extern => ValType::ExternRef,
        };
        Self::new(ty, val)
    }
}

impl From<TypedRawVal> for TypedRawRef {
    fn from(value: TypedRawVal) -> Self {
        let ty = match value.ty() {
            ValType::FuncRef => RefType::Func,
            ValType::ExternRef => RefType::Extern,
            non_ref => unreachable!("expected reference type but found: {non_ref:?}"),
        };
        let raw = RawRef::from(value.raw());
        Self::new(raw, ty)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn raw_ref_roundtrips_through_raw_val() {
        for bits in [0, 1, u32::MAX as usize] {
            let raw = RawRef::from(bits);
            assert_eq!(raw.is_null(), bits == 0);
            assert_eq!(usize::from(RawRef::from(RawVal::from(raw))), bits);
        }
    }

    #[cfg(target_pointer_width = "64")]
    #[test]
    fn raw_ref_roundtrips_above_u32() {
        let bits = (u32::MAX as usize) + 1;
        let raw = RawRef::from(bits);
        assert!(!raw.is_null());
        assert_eq!(usize::from(raw), bits);
        assert_eq!(usize::from(RawRef::from(RawVal::from(raw))), bits);
    }
}
