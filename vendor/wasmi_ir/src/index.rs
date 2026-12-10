//! Definitions for thin-wrapper index types.

use core::fmt::{self, Write};

macro_rules! for_each_index {
    ($mac:ident) => {
        $mac! {
            /// A Wasmi function instance address.
            ///
            /// # Note
            ///
            /// This is a host-sized offset into an instance's aggregate handle
            /// buffer, not an index into a Wasm module's `u32` function space.
            FuncAddr(pub(crate) usize);
            /// A deduplicated Wasmi function type.
            ///
            /// # Note
            ///
            /// This is the host-sized raw representation of an engine's deduplicated
            /// function type and not an index into the Wasm module's type section.
            /// Its engine association is implied by the function body storing it.
            FuncType(pub(crate) usize);
            /// A Wasmi global variable instance address.
            ///
            /// # Note
            ///
            /// This is a host-sized offset into an instance's aggregate handle
            /// buffer, not an index into a Wasm module's `u32` global space.
            GlobalAddr(pub(crate) usize);
            /// A Wasmi linear memory instance address.
            ///
            /// # Note
            ///
            /// This is a host-sized offset into an instance's aggregate handle
            /// buffer, not an index into a Wasm module's `u32` memory space.
            MemoryAddr(pub(crate) usize);
            /// A Wasmi table instance address.
            ///
            /// # Note
            ///
            /// This is a host-sized offset into an instance's aggregate handle
            /// buffer, not an index into a Wasm module's `u32` table space.
            TableAddr(pub(crate) usize);
            /// A Wasmi data segment instance address.
            ///
            /// # Note
            ///
            /// This is a host-sized offset into an instance's aggregate handle
            /// buffer, not an index into a Wasm module's `u32` data space.
            DataAddr(pub(crate) usize);
            /// A Wasmi element segment instance address.
            ///
            /// # Note
            ///
            /// This is a host-sized offset into an instance's aggregate handle
            /// buffer, not an index into a Wasm module's `u32` element space.
            ElemAddr(pub(crate) usize);
        }
    };
}

macro_rules! define_index {
    (
        $(
            $( #[$docs:meta] )*
            $name:ident($vis:vis $ty:ty)
        );* $(;)?
    ) => {
        $(
            $( #[$docs] )*
            #[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
            pub struct $name($vis $ty);

            impl From<$name> for $ty {
                fn from(value: $name) -> $ty {
                    value.0
                }
            }

            impl From<$ty> for $name {
                fn from(value: $ty) -> Self {
                    Self(value)
                }
            }
        )*
    };
}
for_each_index!(define_index);

/// A raw-reference to an internal Wasmi function entry.
#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct InternalFunc(pub(crate) usize);

impl From<InternalFunc> for usize {
    #[inline]
    fn from(value: InternalFunc) -> usize {
        value.0
    }
}

impl From<usize> for InternalFunc {
    #[inline]
    fn from(value: usize) -> Self {
        Self(value)
    }
}

impl fmt::Debug for InternalFunc {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("InternalFunc")?;
        f.write_char('(')?;
        f.write_fmt(core::format_args!("0x{:X}", self.0))?;
        f.write_char(')')?;
        Ok(())
    }
}

/// A raw Wasmi stack slot, counted in 64-bit cells.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct RawSlot(pub(crate) usize);

impl From<usize> for RawSlot {
    #[inline]
    fn from(value: usize) -> Self {
        Self(value)
    }
}

impl From<RawSlot> for usize {
    #[inline]
    fn from(value: RawSlot) -> Self {
        value.0
    }
}

/// A Wasmi stack slot index, counted in 64-bit cells.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Slot(pub(crate) RawSlot);

impl From<usize> for Slot {
    #[inline]
    fn from(value: usize) -> Self {
        Self(RawSlot::from(value))
    }
}

impl From<Slot> for usize {
    #[inline]
    fn from(value: Slot) -> Self {
        value.0.into()
    }
}

impl Slot {
    /// Returns the n-th next [`Slot`] from `self` with contiguous index.
    ///
    /// # Note
    ///
    /// - Calling this with `n == 0` just returns `self`.
    /// - This has wrapping semantics with respect to the underlying index.
    pub fn next_n(self, n: usize) -> Self {
        let new_index = self.0.0.wrapping_add(n);
        Self(RawSlot(new_index))
    }

    /// Returns the n-th previous [`Slot`] from `self` with contiguous index.
    ///
    /// # Note
    ///
    /// - Calling this with `n == 0` just returns `self`.
    /// - This has wrapping semantics with respect to the underlying index.
    pub fn prev_n(self, n: usize) -> Self {
        let new_index = self.0.0.wrapping_sub(n);
        Self(RawSlot(new_index))
    }

    /// Returns the [`Slot`] with the next contiguous index.
    pub fn next(self) -> Self {
        self.next_n(1)
    }

    /// Returns the [`Slot`] with the previous contiguous index.
    pub fn prev(self) -> Self {
        self.prev_n(1)
    }
}
