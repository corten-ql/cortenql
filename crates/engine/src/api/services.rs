//! [`Services`]: what an app gives to its resolvers, found by type.
use std::any::{type_name, Any, TypeId};
use std::collections::HashMap;
use std::sync::Arc;

/// What is given to the resolvers of a module from outside, such as a database or a client. There is one service
/// of each type.
///
/// A service is an `Arc<T>`, and `T` is its key. A parameter `database: &Database` or
/// `database: Arc<Database>` of a resolver gets the service that was added as an `Arc<Database>`. `T` can be a trait
/// object: add an `Arc<dyn Trait>`, and take it as `&dyn Trait`. `dyn Trait + Send + Sync` is another type than
/// `dyn Trait`, so write it in both places or in none.
///
/// What a module can make itself needs no entry here: put `#[provide]` on the struct or on the function that
/// makes it. A service that is given here is used in place of a provided one of the same type. The module does not start
/// with a service that nothing in it needs.
///
/// ```ignore
/// pub fn module() -> Result<Resolvers> {
///     let client: Arc<dyn ExternalDataClient> = Arc::new(FilmArchive);
///     let services = Services::default()
///         .with(client)
///         .with(Arc::new(Characters::default()))
///         .with(Arc::new(Cast::default()))
///         .with(Arc::new(data::films()));
///     Ok(resolvers!("filmography", services)?.with_named_fragments(FRAGMENTS))
/// }
///
/// #[resolver]
/// async fn all_characters(
///     ctx: FieldContext<query::AllCharacters>,
///     characters: &Characters,
/// ) -> FieldResult<query::AllCharacters> { ... }
/// ```
#[derive(Clone, Default)]
pub struct Services {
    by_type: HashMap<TypeId, Given>,
}

/// A service that was given, with the name of its type for messages.
#[derive(Clone)]
struct Given {
    type_name: &'static str,
    /// An `Arc<T>`.
    service: Arc<dyn Any + Send + Sync>,
}
impl Services {
    /// Adds a service. Replaces an earlier service of the same type.
    pub fn with<T: ?Sized + Send + Sync + 'static>(mut self, service: Arc<T>) -> Self {
        self.by_type.insert(TypeId::of::<T>(), Given { type_name: type_name::<T>(), service: Arc::new(service) });
        self
    }
    /// Whether nothing was added.
    pub fn is_empty(&self) -> bool {
        self.by_type.is_empty()
    }
    /// The service of type `T`, or `None` if none was added.
    pub fn get<T: ?Sized + Send + Sync + 'static>(&self) -> Option<Arc<T>> {
        self.by_type.get(&TypeId::of::<T>())?.service.downcast_ref::<Arc<T>>().cloned()
    }
    /// The types of all services, with their names.
    pub fn types(&self) -> impl Iterator<Item = (TypeId, &'static str)> + '_ {
        self.by_type.iter().map(|(id, given)| (*id, given.type_name))
    }
}
