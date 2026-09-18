// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/collections/HMap.kt
use std::any::Any;
use std::collections::HashMap;
use std::fmt;
use std::marker::PhantomData;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock};

pub type AnyValue = Arc<dyn Any + Send + Sync>;

/// An immutable collection of typed values, retrieved with identity-based [`Key`]s.
///
/// Upstream checks a value's runtime class when it is stored. Here the compiler ties each
/// key to its value type, including type arguments, so that check cannot fail.
#[derive(Clone, Default)]
pub struct HMap(Arc<HashMap<u64, AnyValue>>);

impl HMap {
    /// The value for `key`, or an error if the key is not present. A nullable value is a
    /// key of type `Option<T>`.
    pub fn get<T: Any + Send + Sync>(&self, key: &Key<T>) -> Result<&T, NoSuchElementException> {
        let value = self.0.get(&key.id).ok_or_else(|| {
            NoSuchElementException(format!("No value for '{key}'"))
        })?;
        Ok(value.downcast_ref().expect("a key only ever stores its own type"))
    }

    pub fn contains<T>(&self, key: &Key<T>) -> bool {
        self.0.contains_key(&key.id)
    }

    /// A map holding `value` at [`DEFAULT_KEY`].
    pub fn singleton(value: Option<AnyValue>) -> Self {
        HMapBuilder::new().put(&DEFAULT_KEY, value).build()
    }
}

/// Identifies a value of type `T`. Every call to [`Key::of`] creates a distinct key, even
/// with an equal name and type. Clones are the same key.
pub struct Key<T> {
    id: u64,
    name: Arc<str>,
    value_type: PhantomData<fn() -> T>,
}
impl<T> Key<T> {
    pub fn of(name: &str) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(0);
        Self {
            id: NEXT.fetch_add(1, Ordering::Relaxed),
            name: name.into(),
            value_type: PhantomData,
        }
    }
    pub fn name(&self) -> &str {
        &self.name
    }
}
impl<T> Clone for Key<T> {
    fn clone(&self) -> Self {
        Self { id: self.id, name: self.name.clone(), value_type: PhantomData }
    }
}
impl<T> PartialEq for Key<T> {
    fn eq(&self, other: &Self) -> bool {
        self.id == other.id
    }
}
impl<T> Eq for Key<T> {}
impl<T> fmt::Display for Key<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "Key@{:x}<{}>({})", self.id, std::any::type_name::<T>(), self.name)
    }
}
impl<T> fmt::Debug for Key<T> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        fmt::Display::fmt(self, f)
    }
}

/// Kotlin: `HMap.Key.DEFAULT`.
pub static DEFAULT_KEY: LazyLock<Key<Option<AnyValue>>> = LazyLock::new(|| Key::of("DEFAULT"));

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NoSuchElementException(pub String);
impl fmt::Display for NoSuchElementException {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}
impl std::error::Error for NoSuchElementException {}
impl vd_shared_errors::throwable::ViaductException for NoSuchElementException {}

#[derive(Default)]
pub struct HMapBuilder(HashMap<u64, AnyValue>);
impl HMapBuilder {
    pub fn new() -> Self {
        Self::default()
    }
    pub fn put<T: Any + Send + Sync>(&mut self, key: &Key<T>, value: T) -> &mut Self {
        self.0.insert(key.id, Arc::new(value));
        self
    }
    /// Moves the current values into a map. The builder starts over empty.
    pub fn build(&mut self) -> HMap {
        HMap(Arc::new(std::mem::take(&mut self.0)))
    }
}
