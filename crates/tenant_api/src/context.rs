use std::any::Any;
use std::sync::Arc;

use viaduct_engine::api::engine_execution_context::EngineExecutionContext;
use viaduct_engine::api::engine_object_data::GraphQLObjectType;
use viaduct_engine::api::engine_schema::EngineSchema;
use viaduct_engine::api::global_id_codec::GlobalIDCodec;
use viaduct_errors::exceptions::TenantUsageException;
use viaduct_errors::throwable::{IllegalArgumentException, Throwable};

use crate::global_id::GlobalID;
use crate::reflect::{NodeObject, NodeOutput};

/// What generated types need to convert values: the schema and the ID codec. Cheap to clone.
/// Kotlin: `ExecutionContext` and `InternalContext`.
#[derive(Clone)]
pub struct Context(Arc<Inner>);

struct Inner {
    schema: EngineSchema,
    codec: Arc<dyn GlobalIDCodec>,
    request_context: Option<Arc<dyn Any + Send + Sync>>,
}

impl Context {
    pub fn new(
        schema: EngineSchema,
        codec: Arc<dyn GlobalIDCodec>,
        request_context: Option<Arc<dyn Any + Send + Sync>>,
    ) -> Self {
        Self(Arc::new(Inner { schema, codec, request_context }))
    }
    pub fn from_engine(engine: &dyn EngineExecutionContext) -> Self {
        let schema: &EngineSchema = engine.full_schema();
        Self::new(schema.clone(), engine.global_id_codec().clone(), engine.request_context().cloned())
    }
    pub fn schema(&self) -> &EngineSchema {
        &self.0.schema
    }
    /// What the caller of the request passed along, if it has this type.
    pub fn request_context<T: Any>(&self) -> Option<&T> {
        self.0.request_context.as_deref()?.downcast_ref()
    }
    pub fn global_id_for<T: NodeObject>(&self, internal_id: impl Into<String>) -> GlobalID<T> {
        GlobalID::new(internal_id)
    }
    pub fn global_id_string_for<T: NodeObject>(&self, internal_id: &str) -> String {
        self.0.codec.serialize(T::NAME, internal_id)
    }
    pub fn serialize_global_id<T: NodeOutput>(&self, id: &GlobalID<T>) -> String {
        self.0.codec.serialize(id.type_name(), id.internal_id())
    }
    /// Fails if the text is not a global ID or if its type is not a node type. Does not check that
    /// the type is `T`, as upstream.
    pub fn deserialize_global_id<T: NodeOutput>(&self, text: &str) -> Result<GlobalID<T>, Throwable> {
        let decoded = self.0.codec.deserialize(text).map_err(|e| {
            if e.is::<IllegalArgumentException>() {
                TenantUsageException::new(format!("Invalid GlobalID: \"{text}\""), Some(e)).into()
            } else {
                e
            }
        })?;
        let ty = self.schema().schema().get_object(&decoded.type_name);
        if !ty.is_some_and(|ty| ty.implements_interfaces.iter().any(|interface| interface.name == "Node")) {
            let message = format!("type `{}` from GlobalID '{text}' is not a NodeObject", decoded.type_name);
            return Err(IllegalArgumentException(message).into());
        }
        Ok(GlobalID::of_type(decoded.type_name, decoded.local_id))
    }
    pub(crate) fn object_type(&self, name: &str) -> Result<GraphQLObjectType, Throwable> {
        let ty = self.schema().schema().get_object(name);
        Ok(ty.ok_or_else(|| IllegalArgumentException(format!("Type {name} does not exist in schema.")))?.clone())
    }
}
