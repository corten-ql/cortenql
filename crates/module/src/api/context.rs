//! [`Context`]: what generated types and builders need from the request they belong to.
use std::any::Any;
use std::sync::Arc;

use cortenql_engine::api::engine_execution_context::EngineExecutionContext;
use cortenql_engine::api::engine_object_data::GraphQLObjectType;
use cortenql_engine::api::engine_schema::EngineSchema;
use cortenql_engine::api::global_id_codec::GlobalIDCodec;
use cortenql_errors::exceptions::{shortened, UsageException};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

use crate::api::global_id::GlobalID;
use crate::api::reflect::{NodeObject, NodeOutput};

/// What generated types need to convert values: the full schema, the codec of global IDs, and the context of
/// the request. Cheap to clone.
///
/// Resolvers rarely create one. Every resolver context dereferences to it, so a `&FieldContext` or a
/// `&NodeContext` can be passed wherever a `&Context` is needed, such as to the builder of a type.
#[derive(Clone)]
pub struct Context(Arc<Inner>);

/// The shared content of a [`Context`].
struct Inner {
    schema: EngineSchema,
    codec: Arc<dyn GlobalIDCodec>,
    request_context: Option<Arc<dyn Any + Send + Sync>>,
}

impl Context {
    /// A context from its parts. `request_context` is what the service attached to the request, if anything.
    pub fn new(
        schema: EngineSchema,
        codec: Arc<dyn GlobalIDCodec>,
        request_context: Option<Arc<dyn Any + Send + Sync>>,
    ) -> Self {
        Self(Arc::new(Inner { schema, codec, request_context }))
    }
    /// The context of an execution of the engine: its full schema, ID codec and request context.
    pub fn from_engine(engine: &dyn EngineExecutionContext) -> Self {
        let schema: &EngineSchema = engine.full_schema();
        Self::new(schema.clone(), engine.global_id_codec().clone(), engine.request_context().cloned())
    }
    /// The full schema, which resolvers work on whatever schema the client uses.
    pub fn schema(&self) -> &EngineSchema {
        &self.0.schema
    }
    /// What the service attached to the request with `ExecutionInput`, if there is something and it has the type
    /// `T`. `None` otherwise.
    ///
    /// ```no_run
    /// # include!(concat!(env!("CARGO_MANIFEST_DIR"), "/testdata/examples.rs"));
    /// struct Role(String);
    ///
    /// fn require_admin(ctx: &Context) -> Result<()> {
    ///     match ctx.request_context() {
    ///         Some(Role(role)) if role == "admin" => Ok(()),
    ///         _ => Err(Throwable::message("Only for admins")),
    ///     }
    /// }
    /// # fn main() {}
    /// ```
    pub fn request_context<T: Any>(&self) -> Option<&T> {
        self.0.request_context.as_deref()?.downcast_ref()
    }
    /// The global ID of the node of type `T` with this internal ID. The same as `GlobalID::new`, with the type
    /// inferred from where the ID is used.
    pub fn global_id_for<T: NodeObject>(&self, internal_id: impl Into<String>) -> GlobalID<T> {
        GlobalID::new(internal_id)
    }
    /// The text that clients see for the ID of the node of type `T` with this internal ID.
    pub fn global_id_string_for<T: NodeObject>(&self, internal_id: &str) -> String {
        self.0.codec.serialize(T::NAME, internal_id)
    }
    /// The text that clients see for a global ID, made by the codec of the service.
    pub fn serialize_global_id<T: NodeOutput>(&self, id: &GlobalID<T>) -> String {
        self.0.codec.serialize(id.type_name(), id.internal_id())
    }
    /// Reads the text of a global ID.
    ///
    /// Fails with a `UsageException` if the text is not a global ID, or not one of a `T`: its type must be `T`, or
    /// implement it if `T` is an interface. A client can send any ID, so without this check the internal ID of an author
    /// could be taken for that of a book.
    pub fn deserialize_global_id<T: NodeOutput>(&self, text: &str) -> Result<GlobalID<T>, Throwable> {
        let decoded = self.0.codec.deserialize(text).map_err(|e| {
            if e.is::<IllegalArgumentException>() {
                UsageException::new(format!("Invalid GlobalID: \"{}\"", shortened(text)), Some(e)).into()
            } else {
                e
            }
        })?;
        let ty = self.schema().schema().get_object(&decoded.type_name);
        let is_or_implements = |name: &str| {
            ty.is_some_and(|ty| {
                ty.name == name || ty.implements_interfaces.iter().any(|interface| interface.name == name)
            })
        };
        if !is_or_implements("Node") || !is_or_implements(T::NAME) {
            let (text, expected, actual) = (shortened(text), T::NAME, shortened(&decoded.type_name));
            let message = format!("Invalid GlobalID: \"{text}\" is an ID of the type {actual} and not of {expected}");
            return Err(UsageException::new(message, None).into());
        }
        Ok(GlobalID::of_type(decoded.type_name, decoded.local_id))
    }
    /// The object type with this name in the full schema. Fails if there is none.
    pub(crate) fn object_type(&self, name: &str) -> Result<GraphQLObjectType, Throwable> {
        let ty = self.schema().schema().get_object(name);
        Ok(ty.ok_or_else(|| IllegalArgumentException(format!("Type {name} does not exist in schema.")))?.clone())
    }
}
