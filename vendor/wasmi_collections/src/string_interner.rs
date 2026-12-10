//! Data structure to efficiently store and deduplicate strings.

#[cfg(all(
    feature = "hash-collections",
    not(feature = "prefer-btree-collections")
))]
mod detail {
    use super::{GetOrInternWithHint, Sym};
    use crate::hash;
    use string_interner::{StringInterner, Symbol, backend::BufferBackend};

    pub type StringInternerImpl = StringInterner<BufferBackend<Sym>, hash::RandomState>;

    impl GetOrInternWithHint for StringInternerImpl {
        #[inline]
        fn get_or_intern_with_hint<T>(&mut self, string: T, _hint: super::InternHint) -> Sym
        where
            T: AsRef<str>,
        {
            self.get_or_intern(string)
        }
    }

    impl Symbol for Sym {
        #[inline]
        fn try_from_usize(index: usize) -> Option<Self> {
            Some(Self::from_usize(index))
        }

        #[inline]
        fn to_usize(self) -> usize {
            self.into_usize()
        }
    }
}

#[cfg(any(
    not(feature = "hash-collections"),
    feature = "prefer-btree-collections"
))]
mod detail;

/// Internment hint to speed-up certain use cases.
#[derive(Debug, Copy, Clone)]
pub enum InternHint {
    /// No hint is given to the [`StringInterner`].
    None,
    /// Hint that the string to be interned likely already exists.
    LikelyExists,
    /// Hint that the string to be interned likely does not yet exist.
    LikelyNew,
}

/// Symbols returned by the [`StringInterner`] to resolve interned strings.
///
/// The symbol is the host `usize` index (or, for the hash backend, the
/// host `usize` byte offset) of the interned string, so every string the
/// interner can hold has a representable symbol on the host.
#[derive(Debug, Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Sym(usize);

impl Sym {
    /// Creates a new [`Sym`] from the `usize` value.
    pub fn from_usize(value: usize) -> Self {
        Self(value)
    }

    /// Returns the value of the [`Sym`] as `usize`.
    pub fn into_usize(self) -> usize {
        self.0
    }
}

/// Efficiently interns and deduplicates strings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StringInterner {
    inner: detail::StringInternerImpl,
}

impl Default for StringInterner {
    #[inline]
    fn default() -> Self {
        Self::new()
    }
}

impl StringInterner {
    /// Creates a new empty [`StringInterner`].
    #[inline]
    pub fn new() -> Self {
        Self {
            inner: detail::StringInternerImpl::new(),
        }
    }

    /// Returns the number of strings interned by the [`StringInterner`].
    #[inline]
    pub fn len(&self) -> usize {
        self.inner.len()
    }

    /// Returns `true` if the [`StringInterner`] has no interned strings.
    #[inline]
    pub fn is_empty(&self) -> bool {
        self.inner.is_empty()
    }

    /// Returns the symbol for the given string if any.
    ///
    /// Can be used to query if a string has already been interned without interning.
    #[inline]
    pub fn get<T>(&self, string: T) -> Option<Sym>
    where
        T: AsRef<str>,
    {
        self.inner.get(string)
    }

    /// Interns the given string.
    ///
    /// Returns a symbol for resolution into the original string.
    ///
    /// # Panics
    ///
    /// If the interner already interns the maximum number of strings possible
    /// by the chosen symbol type.
    #[inline]
    pub fn get_or_intern<T>(&mut self, string: T) -> Sym
    where
        T: AsRef<str>,
    {
        self.inner.get_or_intern_with_hint(string, InternHint::None)
    }

    /// Interns the given string with usage hint.
    ///
    /// Returns a symbol for resolution into the original string.
    ///
    /// # Panics
    ///
    /// If the interner already interns the maximum number of strings possible
    /// by the chosen symbol type.
    #[inline]
    pub fn get_or_intern_with_hint<T>(&mut self, string: T, hint: InternHint) -> Sym
    where
        T: AsRef<str>,
    {
        self.inner.get_or_intern_with_hint(string, hint)
    }

    /// Returns the string for the given symbol if any.
    #[inline]
    pub fn resolve(&self, symbol: Sym) -> Option<&str> {
        self.inner.resolve(symbol)
    }
}

/// Extension trait for [`StringInterner`] backends.
trait GetOrInternWithHint {
    /// Interns the given string with usage hint.
    ///
    /// Returns a symbol for resolution into the original string.
    ///
    /// # Panics
    ///
    /// If the interner already interns the maximum number of strings possible
    /// by the chosen symbol type.
    fn get_or_intern_with_hint<T>(&mut self, string: T, hint: InternHint) -> Sym
    where
        T: AsRef<str>;
}

#[cfg(test)]
mod tests {
    use super::{InternHint, StringInterner, Sym};

    #[test]
    fn sym_usize_round_trip() {
        // Synthetic values only: no interner ever holds this many strings.
        for value in [0usize, 1, u32::MAX as usize, usize::MAX] {
            assert_eq!(Sym::from_usize(value).into_usize(), value);
        }
        if let Some(above_u32) = (u32::MAX as usize).checked_add(1) {
            assert_eq!(Sym::from_usize(above_u32).into_usize(), above_u32);
        }
        assert!(Sym::from_usize(usize::MAX) >= Sym::from_usize(u32::MAX as usize));
    }

    #[cfg(all(
        feature = "hash-collections",
        not(feature = "prefer-btree-collections")
    ))]
    #[test]
    fn hash_backend_symbol_round_trip() {
        for value in [0usize, 1, u32::MAX as usize, usize::MAX] {
            assert_eq!(
                <Sym as ::string_interner::Symbol>::try_from_usize(value),
                Some(Sym::from_usize(value))
            );
            assert_eq!(
                <Sym as ::string_interner::Symbol>::to_usize(Sym::from_usize(value)),
                value
            );
        }
    }

    #[test]
    fn interner_deduplicates_and_resolves() {
        let mut interner = StringInterner::new();
        assert!(interner.is_empty());
        let module = interner.get_or_intern_with_hint("module", InternHint::LikelyExists);
        let name = interner.get_or_intern_with_hint("name", InternHint::LikelyNew);
        let other = interner.get_or_intern("other");
        assert_eq!(interner.len(), 3);
        assert_eq!(interner.get_or_intern("module"), module);
        assert_eq!(interner.get("module"), Some(module));
        assert_eq!(interner.get("name"), Some(name));
        assert_eq!(interner.get("missing"), None);
        assert_eq!(interner.resolve(module), Some("module"));
        assert_eq!(interner.resolve(name), Some("name"));
        assert_eq!(interner.resolve(other), Some("other"));
        assert_eq!(interner.resolve(Sym::from_usize(usize::MAX)), None);
    }
}
