// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/memoize/Memoize.kt
//
// Upstream repeats each overload for one to seven arguments. Here a function of several
// arguments takes them as one tuple.
use std::collections::HashMap;
use std::convert::Infallible;
use std::hash::Hash;
use std::sync::Mutex;

const DEFAULT_CAPACITY: usize = 256;

/// A memoization cache with the semantics of `ConcurrentMap.getOrPut`.
///
/// The value is computed without holding the lock, so a function may call itself. Racing
/// callers may compute the same key twice, and all of them get the value stored first.
pub struct MemoCache<K, V>(Mutex<HashMap<K, V>>);

impl<K, V> Default for MemoCache<K, V> {
    fn default() -> Self {
        Self(Mutex::new(HashMap::with_capacity(DEFAULT_CAPACITY)))
    }
}

impl<K: Eq + Hash, V: Clone> MemoCache<K, V> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn get_or_put(&self, key: K, default_value: impl FnOnce() -> V) -> V {
        let result: Result<V, Infallible> = self.try_get_or_put(key, || Ok(default_value()));
        match result {
            Ok(value) => value,
        }
    }

    /// A failed computation is not cached, so the next call retries it.
    pub fn try_get_or_put<E>(
        &self,
        key: K,
        default_value: impl FnOnce() -> Result<V, E>,
    ) -> Result<V, E> {
        if let Some(found) = self.lock().get(&key) {
            return Ok(found.clone());
        }
        let value = default_value()?;
        Ok(self.lock().entry(key).or_insert(value).clone())
    }

    pub fn len(&self) -> usize {
        self.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        self.len() == 0
    }

    fn lock(&self) -> std::sync::MutexGuard<'_, HashMap<K, V>> {
        // No user code runs under the lock except `Clone`, `Eq` and `Hash`.
        self.0.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

/// Caches `f` by its argument.
pub fn memoize<A: Clone + Eq + Hash, R: Clone>(f: impl Fn(A) -> R) -> impl Fn(A) -> R {
    memoize_by(MemoCache::new(), A::clone, f)
}

/// Caches `f` in `cache`, under the key that `key_mapper` derives from the argument.
pub fn memoize_by<A, K: Eq + Hash, R: Clone>(
    cache: impl std::borrow::Borrow<MemoCache<K, R>>,
    key_mapper: impl Fn(&A) -> K,
    f: impl Fn(A) -> R,
) -> impl Fn(A) -> R {
    move |a| cache.borrow().get_or_put(key_mapper(&a), || f(a))
}

/// [`memoize_by`] for a fallible function. Only successes are cached.
pub fn try_memoize_by<A, K: Eq + Hash, R: Clone, E>(
    cache: impl std::borrow::Borrow<MemoCache<K, R>>,
    key_mapper: impl Fn(&A) -> K,
    f: impl Fn(A) -> Result<R, E>,
) -> impl Fn(A) -> Result<R, E> {
    move |a| cache.borrow().try_get_or_put(key_mapper(&a), || f(a))
}
