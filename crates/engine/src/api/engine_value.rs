//! The values that resolvers return and that objects hold.
//!
//! Besides plain values, a resolver can return references that the engine resolves later, and wrappers
//! that change how the fields below are resolved. See `resolution_policy` for the effect of those.
use std::any::Any;
use std::fmt;
use std::sync::Arc;

use cortenql_errors::throwable::IllegalArgumentException;
use serde_json::Value;

use crate::api::engine_object_data::{
    EngineObjectData, GraphQLObjectType, NodeReference, RootFieldReference, SyncEngineObjectData,
};

/// A value produced by a resolver or read from an object. Kotlin uses `Any?` for these.
/// Cheap to clone, except for large JSON scalars.
#[derive(Clone, Default)]
pub enum EngineValue {
    /// GraphQL null.
    #[default]
    Null,
    /// A scalar or an enum value. An object here is the value of a JSON scalar, not a GraphQL object.
    Scalar(Value),
    /// A list. Its items can be of any variant.
    List(Arc<[EngineValue]>),
    /// An object, whose fields may still be resolving.
    Object(Arc<dyn EngineObjectData>),
    /// A node that the engine resolves by its global ID when its fields are needed.
    NodeReference(Arc<dyn NodeReference>),
    /// A root field that the engine resolves when the value is needed.
    RootFieldReference(Arc<dyn RootFieldReference>),
    /// A value that provides everything below it. See [`ParentManagedValue`].
    ParentManaged(ParentManagedValue),
    /// A value below a parent managed one whose fields are resolved normally again.
    /// See [`StandardResolutionValue`].
    StandardResolution(StandardResolutionValue),
    /// A value that contains some of the fields below it. See [`ParentSuppliedValue`].
    ParentSupplied(ParentSuppliedValue),
    /// A value only its tenant understands. Its fields must have resolvers.
    Opaque(Arc<dyn Any + Send + Sync>),
}

impl EngineValue {
    /// Whether this is [`EngineValue::Null`]. A wrapper around null is not null.
    pub fn is_null(&self) -> bool {
        matches!(self, Self::Null)
    }

    /// `None` if this contains anything other than scalars and lists.
    pub fn to_json(&self) -> Option<Value> {
        match self {
            Self::Null => Some(Value::Null),
            Self::Scalar(value) => Some(value.clone()),
            Self::List(values) => values.iter().map(Self::to_json).collect::<Option<_>>().map(Value::Array),
            _ => None,
        }
    }
}

impl From<Value> for EngineValue {
    fn from(value: Value) -> Self {
        match value {
            Value::Null => Self::Null,
            Value::Array(values) => Self::List(values.into_iter().map(Self::from).collect()),
            value => Self::Scalar(value),
        }
    }
}
impl From<Vec<EngineValue>> for EngineValue {
    fn from(values: Vec<EngineValue>) -> Self {
        Self::List(values.into())
    }
}
impl From<Arc<dyn EngineObjectData>> for EngineValue {
    fn from(data: Arc<dyn EngineObjectData>) -> Self {
        Self::Object(data)
    }
}
impl From<Arc<dyn SyncEngineObjectData>> for EngineValue {
    fn from(data: Arc<dyn SyncEngineObjectData>) -> Self {
        Self::Object(data)
    }
}

/// Scalars and lists compare by content, and everything else by identity.
impl PartialEq for EngineValue {
    fn eq(&self, other: &Self) -> bool {
        fn same<T: ?Sized>(a: &Arc<T>, b: &Arc<T>) -> bool {
            std::ptr::addr_eq(Arc::as_ptr(a), Arc::as_ptr(b))
        }
        match (self, other) {
            (Self::Null, Self::Null) => true,
            (Self::Scalar(a), Self::Scalar(b)) => a == b,
            (Self::List(a), Self::List(b)) => a == b,
            (Self::Object(a), Self::Object(b)) => same(a, b),
            (Self::NodeReference(a), Self::NodeReference(b)) => same(a, b),
            (Self::RootFieldReference(a), Self::RootFieldReference(b)) => same(a, b),
            (Self::ParentManaged(a), Self::ParentManaged(b)) => a == b,
            (Self::StandardResolution(a), Self::StandardResolution(b)) => a == b,
            (Self::ParentSupplied(a), Self::ParentSupplied(b)) => {
                a.value == b.value && same(&a.is_supplied, &b.is_supplied)
            }
            (Self::Opaque(a), Self::Opaque(b)) => same(a, b),
            _ => false,
        }
    }
}

/// Objects show only their type, since their fields may hold private data or still be resolving.
impl fmt::Debug for EngineValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Null => f.write_str("null"),
            Self::Scalar(value) => write!(f, "{value}"),
            Self::List(values) => f.debug_list().entries(values.iter()).finish(),
            Self::Object(data) => write!(f, "Object({})", data.object_type().name),
            Self::NodeReference(node) => write!(f, "NodeReference({})", node.object_type().name),
            Self::RootFieldReference(root) => write!(f, "RootFieldReference({})", root.root_field_path().join(".")),
            Self::ParentManaged(value) => value.fmt(f),
            Self::StandardResolution(value) => value.fmt(f),
            Self::ParentSupplied(value) => write!(f, "ParentSuppliedValue({:?})", value.value),
            Self::Opaque(_) => f.write_str("Opaque"),
        }
    }
}

/// Returned by a resolver that provides everything below its field. The engine skips the resolvers
/// of the nested fields and reads their values from this one.
#[derive(Debug, Clone, PartialEq)]
pub struct ParentManagedValue {
    value: Arc<EngineValue>,
}

/// Returned below a [`ParentManagedValue`] by a field whose own fields should be resolved normally
/// again, such as a reference to a node.
#[derive(Debug, Clone, PartialEq)]
pub struct StandardResolutionValue {
    value: Arc<EngineValue>,
}

/// Returned by a resolver whose value already contains some of the fields below it, including
/// fields that have resolvers of their own.
///
/// The fields below are resolved normally. When the field is materialized, the supplied fields are
/// read from this value, and a missing one is fetched by running this field's resolver again.
#[derive(Clone)]
pub struct ParentSuppliedValue {
    value: Arc<EngineValue>,
    /// Tells for an object type and a field name whether the value contains the field.
    is_supplied: Arc<dyn Fn(&GraphQLObjectType, &str) -> bool + Send + Sync>,
}

impl ParentManagedValue {
    /// Fails for another `ParentManagedValue` or a `StandardResolutionValue`.
    pub fn new(value: EngineValue) -> Result<Self, IllegalArgumentException> {
        reject_nesting("ParentManagedValue", &value, false)?;
        Ok(Self { value: Arc::new(value) })
    }
    /// The wrapped value.
    pub fn value(&self) -> &EngineValue {
        &self.value
    }
}

impl StandardResolutionValue {
    /// Fails for another `StandardResolutionValue` or a `ParentManagedValue`.
    pub fn new(value: EngineValue) -> Result<Self, IllegalArgumentException> {
        reject_nesting("StandardResolutionValue", &value, false)?;
        Ok(Self { value: Arc::new(value) })
    }
    /// The wrapped value.
    pub fn value(&self) -> &EngineValue {
        &self.value
    }
}

impl ParentSuppliedValue {
    /// Fails for a value that is itself one of the three wrappers.
    pub fn new(
        value: EngineValue,
        is_supplied: impl Fn(&GraphQLObjectType, &str) -> bool + Send + Sync + 'static,
    ) -> Result<Self, IllegalArgumentException> {
        reject_nesting("ParentSuppliedValue", &value, true)?;
        Ok(Self { value: Arc::new(value), is_supplied: Arc::new(is_supplied) })
    }
    /// The wrapped value.
    pub fn value(&self) -> &EngineValue {
        &self.value
    }
    /// Whether the value contains this field of this object type, so that it need not be resolved.
    pub fn is_supplied(&self, object_type: &GraphQLObjectType, field_name: &str) -> bool {
        (self.is_supplied)(object_type, field_name)
    }
}

/// Fails if `value` is a wrapper that `wrapper` cannot contain. A [`ParentSuppliedValue`] is rejected only
/// with `reject_supplied`.
fn reject_nesting(wrapper: &str, value: &EngineValue, reject_supplied: bool) -> Result<(), IllegalArgumentException> {
    let inner = match value {
        EngineValue::ParentManaged(_) => "ParentManagedValue",
        EngineValue::StandardResolution(_) => "StandardResolutionValue",
        EngineValue::ParentSupplied(_) if reject_supplied => "ParentSuppliedValue",
        _ => return Ok(()),
    };
    Err(IllegalArgumentException(format!("A {wrapper} cannot contain a {inner}")))
}
