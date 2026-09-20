use std::any::{type_name, Any, TypeId};
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

use vd_shared_errors::throwable::Throwable;

/// Context for the fields below an object, with at most one value per type. It keeps the context of
/// different parts of the engine apart. Immutable, and cheap to clone.
#[derive(Clone, Default)]
pub struct CompositeLocalContext(Arc<HashMap<TypeId, Arc<dyn Any + Send + Sync>>>);

impl CompositeLocalContext {
    /// Adds a value, or replaces the one of the same type. Kotlin: `addOrUpdate`.
    #[must_use]
    pub fn with<T: Any + Send + Sync>(&self, value: impl Into<Arc<T>>) -> Self {
        let mut contexts = (*self.0).clone();
        let value: Arc<T> = value.into();
        contexts.insert(TypeId::of::<T>(), value);
        Self(Arc::new(contexts))
    }
    pub fn get<T: Any + Send + Sync>(&self) -> Option<Arc<T>> {
        self.0.get(&TypeId::of::<T>())?.clone().downcast().ok()
    }
    /// Fails if there is no value of this type. Kotlin: `findLocalContextForType`.
    pub fn find<T: Any + Send + Sync>(&self) -> Result<Arc<T>, Throwable> {
        self.get().ok_or_else(|| Throwable::message(format!("No context of type {}.", type_name::<T>())))
    }
}
impl fmt::Debug for CompositeLocalContext {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "CompositeLocalContext({} values)", self.0.len())
    }
}
