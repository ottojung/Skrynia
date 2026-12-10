use crate::{
    StoreContext,
    store::{PrunedStore, Store, StoreInner},
};
use core::sync::atomic::{AtomicUsize, Ordering};

/// Returns the next identifier of `counter`.
///
/// Returns `None` if the identifier space is exhausted instead of wrapping
/// around and aliasing an earlier identity.
pub(crate) fn next_id(counter: &AtomicUsize) -> Option<usize> {
    counter
        .fetch_update(Ordering::AcqRel, Ordering::Acquire, |id| id.checked_add(1))
        .ok()
}

/// A unique store identifier.
///
/// # Note
///
/// Used to differentiate different store instances. The identifier is
/// host-sized and its counter never wraps around.
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct StoreId(usize);

impl StoreId {
    /// Returns a new unique [`StoreId`].
    pub(super) fn new() -> Self {
        /// An atomic, static store identifier counter.
        static STORE_ID: AtomicUsize = AtomicUsize::new(0);
        let next = next_id(&STORE_ID).expect("store identifier space exhausted");
        Self(next)
    }
}

/// A value associated to a [`Store`].
#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub struct Stored<T> {
    /// The identifier of the associated store.
    store: StoreId,
    /// The stored value.
    value: T,
}

/// Trait implemented by utilities that can wrap or unwrap [`Stored`] values.
pub trait AsStoreId: Copy {
    /// Wraps the given `value` as [`Stored<T>`] associating it with `self`.
    fn wrap<T>(self, value: T) -> Stored<T>;

    /// Unwraps the given [`Stored<T>`] reference and returns the `T`.
    ///
    /// Returns `None` if `value` does not originate from `self`.
    fn unwrap<T>(self, value: &Stored<T>) -> Option<&T>;
}

impl AsStoreId for StoreId {
    #[inline]
    fn wrap<T>(self, value: T) -> Stored<T> {
        Stored { store: self, value }
    }

    #[inline]
    fn unwrap<T>(self, value: &Stored<T>) -> Option<&T> {
        if value.store != self {
            return None;
        }
        Some(&value.value)
    }
}

impl AsStoreId for &'_ StoreId {
    #[inline]
    fn wrap<T>(self, value: T) -> Stored<T> {
        <StoreId as AsStoreId>::wrap(*self, value)
    }

    #[inline]
    fn unwrap<T>(self, value: &Stored<T>) -> Option<&T> {
        <StoreId as AsStoreId>::unwrap(*self, value)
    }
}

impl AsStoreId for &'_ StoreInner {
    #[inline]
    fn wrap<T>(self, value: T) -> Stored<T> {
        self.id().wrap(value)
    }

    #[inline]
    fn unwrap<T>(self, value: &Stored<T>) -> Option<&T> {
        self.id().unwrap(value)
    }
}

impl<D> AsStoreId for &'_ Store<D> {
    #[inline]
    fn wrap<T>(self, value: T) -> Stored<T> {
        self.inner.wrap(value)
    }

    #[inline]
    fn unwrap<T>(self, value: &Stored<T>) -> Option<&T> {
        self.inner.unwrap(value)
    }
}

impl AsStoreId for &'_ PrunedStore {
    #[inline]
    fn wrap<T>(self, value: T) -> Stored<T> {
        self.inner().wrap(value)
    }

    #[inline]
    fn unwrap<T>(self, value: &Stored<T>) -> Option<&T> {
        self.inner().unwrap(value)
    }
}

impl<S> AsStoreId for StoreContext<'_, S> {
    #[inline]
    fn wrap<T>(self, value: T) -> Stored<T> {
        self.store.wrap(value)
    }

    #[inline]
    fn unwrap<T>(self, value: &Stored<T>) -> Option<&T> {
        self.store.unwrap(value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn id_counter_fails_instead_of_wrapping() {
        let counter = AtomicUsize::new(usize::MAX - 1);
        assert_eq!(next_id(&counter), Some(usize::MAX - 1));
        assert_eq!(next_id(&counter), None);
        assert_eq!(counter.load(Ordering::Relaxed), usize::MAX);
    }

    #[test]
    fn boundary_store_ids_keep_ownership_distinct() {
        let low = StoreId(0);
        let high = StoreId(usize::MAX);
        let stored = high.wrap(42_u32);
        assert_eq!(high.unwrap(&stored), Some(&42));
        assert_eq!(low.unwrap(&stored), None);
    }
}
