//! Object types: what the generated struct of each object type consists of, and how its fields are read.
use std::sync::Arc;

use cortenql_engine::api::engine_object_data::{
    EngineObject, EngineObjectData, GraphQLObjectType, NodeReference, RootFieldReference,
};
use cortenql_engine::api::engine_value::EngineValue;
use cortenql_engine::api::exceptions::FieldErrorsException;
use cortenql_engine::api::resolved_engine_object_data::TypeInfo;
use cortenql_errors::exceptions::{
    handle_accessor_errors, handle_framework_errors, ErroneousFieldException, FrameworkException, ResolverException,
};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};
use cortenql_errors::unset_field_exception::UnsetFieldException;

use crate::api::context::Context;
use crate::api::output_value::{usage_error, OutputValue};
use crate::api::reflect::{CompositeOutput, OutputField};

/// The value of the engine behind a generated object type: data, or a reference that the engine resolves
/// later.
#[derive(Clone)]
pub enum EngineObjectRef {
    /// An object with fields, built by a resolver or resolved by the engine.
    Data(Arc<dyn EngineObjectData>),
    /// Created with `node_ref`. Only its ID can be read.
    Node(Arc<NodeReference>),
    /// Created with `root_field_ref`. Nothing of it can be read.
    RootField(Arc<RootFieldReference>),
}
impl EngineObjectRef {
    /// The object type of the value in the schema.
    pub fn object_type(&self) -> &GraphQLObjectType {
        match self {
            Self::Data(data) => data.object_type(),
            Self::Node(node) => node.object_type(),
            Self::RootField(field) => field.object_type(),
        }
    }
    /// Fails if the value is not an object.
    pub fn from_value(value: &EngineValue) -> Result<Self, Throwable> {
        match value {
            EngineValue::Object(data) => Ok(Self::Data(data.clone())),
            EngineValue::NodeReference(node) => Ok(Self::Node(node.clone())),
            EngineValue::RootFieldReference(field) => Ok(Self::RootField(field.clone())),
            _ => Err(usage_error(format!("Expected value to be an instance of EngineObjectData, got {value:?}"))),
        }
    }
}
impl From<EngineObjectRef> for EngineValue {
    fn from(object: EngineObjectRef) -> Self {
        match object {
            EngineObjectRef::Data(data) => Self::Object(data),
            EngineObjectRef::Node(node) => Self::NodeReference(node),
            EngineObjectRef::RootField(field) => Self::RootFieldReference(field),
        }
    }
}

/// `None` if reading a field failed because the field itself did: its resolver, or the errors that it was set to.
///
/// What the framework added around the failure does not matter. A mistake of the module, a cancellation and any other
/// failure stay errors, because a null in their place would hide them.
pub(crate) fn null_if_the_field_failed<T>(failure: Throwable) -> Result<Option<T>, Throwable> {
    let mut current = Some(&failure);
    while let Some(e) = current {
        if e.is::<ResolverException>() || e.is::<ErroneousFieldException>() || e.is::<FieldErrorsException>() {
            return Ok(None);
        }
        current = if e.is_attributed() { e.cause() } else { None };
    }
    Err(failure)
}

/// What every generated object type consists of.
///
/// There are two ways to read a field. The soft one gives `None` if the field is null or failed to
/// resolve. The strict one, whose methods end in `_or_throw`, gives that failure. Both fail for a
/// mistake in the module's code, such as reading a field that was not selected.
#[derive(Clone)]
pub struct ObjectBase {
    context: Context,
    object: EngineObjectRef,
}
impl ObjectBase {
    /// Wraps a value of the engine. Does not check its type.
    pub fn new(context: Context, object: EngineObjectRef) -> Self {
        Self { context, object }
    }
    /// The context that the values of fields are converted with.
    pub fn context(&self) -> &Context {
        &self.context
    }
    /// The value of the engine behind this object.
    pub fn engine_object(&self) -> &EngineObjectRef {
        &self.object
    }
    /// Gives up the object for the value of the engine behind it.
    pub fn into_engine_object(self) -> EngineObjectRef {
        self.object
    }
    /// The name of the type of this object, also if it was reached through an interface or a union.
    pub fn type_name(&self) -> &str {
        &self.object.object_type().name
    }

    /// Reads a field softly: `None` if the field is null or failed to resolve. `T` is the type of the field
    /// without `Option`. With an `alias`, reads the selection with that name.
    ///
    /// Still fails for a mistake of the module's code, such as a field that was not set or selected, and for
    /// cancellation.
    pub fn read<T: OutputValue>(&self, field_name: &str, alias: Option<&str>) -> Result<Option<T>, Throwable> {
        self.read_or_throw::<Option<T>>(field_name, alias).or_else(null_if_the_field_failed)
    }
    /// Reads a field strictly: the value, or the failure of the field. With an `alias`, reads the selection with
    /// that name.
    ///
    /// Fails with an `UnsetFieldException` if the field was not set or selected, or if the object is a reference
    /// (only the `id` of a node reference can be read), and with the errors of a field that failed to resolve.
    pub fn read_or_throw<T: OutputValue>(&self, field_name: &str, alias: Option<&str>) -> Result<T, Throwable> {
        handle_accessor_errors(&format!("{}.{field_name}", self.type_name()), || self.get(field_name, alias))
    }

    /// Finds the field in the type, takes its value from the object and converts it.
    fn get<T: OutputValue>(&self, field_name: &str, alias: Option<&str>) -> Result<T, Throwable> {
        let selection = alias.unwrap_or(field_name);
        let object_type = self.object.object_type();
        let type_name = &object_type.name;
        let field = object_type.fields.get(field_name);
        let field = field.ok_or_else(|| {
            FrameworkException::new(format!("Field {field_name} not found on type {type_name}"), None)
        })?;
        handle_framework_errors(&format!("{type_name}.{selection}"), || {
            let value = self.engine_value(selection, field_name)?;
            T::read(&self.context, &field.ty, &value)
        })
    }

    /// The value that the object has for the selection. Fails if it has none, or one of another field.
    fn engine_value(&self, selection: &str, field_name: &str) -> Result<EngineValue, Throwable> {
        let object_type = self.object.object_type();
        let unset = |details| Err(UnsetFieldException::new(selection, &TypeInfo(object_type), Some(details)).into());
        let data = match &self.object {
            EngineObjectRef::Node(node) if selection == "id" => return Ok(EngineValue::Scalar(node.id().into())),
            EngineObjectRef::Node(_) => {
                return unset("only id can be accessed on an unresolved Node reference created using Context.node_ref")
            }
            EngineObjectRef::RootField(_) => {
                return unset(
                    "fields cannot be accessed on an unresolved root field reference created using \
                     Context.root_field_ref",
                )
            }
            EngineObjectRef::Data(data) => data,
        };
        let Some(data) = data.as_sync() else {
            let message = format!("Expected resolved data for {}.{field_name}", object_type.name);
            return Err(FrameworkException::new(message, None).into());
        };
        // Objects from JSON can have the aliases of a client, which must not decide what a resolver reads.
        if data.is_other_field(selection, field_name) {
            return unset("the selection with this name is another field");
        }
        data.get(selection)
    }
}

/// An object type. The generated code has a method for each field, so the methods here are only
/// needed for aliases and in generic code.
pub trait Object: CompositeOutput + OutputValue + Clone + Sync {
    /// Does not check the type of the object.
    fn from_base(base: ObjectBase) -> Self;
    /// The value behind this object.
    fn base(&self) -> &ObjectBase;

    /// Reads a field softly, by its marker: `None` if it is null or failed to resolve.
    fn get<F: OutputField<Parent = Self>>(
        &self,
        _field: F,
    ) -> Result<Option<<F::Value as OutputValue>::NonNull>, Throwable> {
        self.base().read(F::NAME, None)
    }
    /// Reads a field strictly, by its marker: the value, or the failure of the field.
    fn get_or_throw<F: OutputField<Parent = Self>>(&self, _field: F) -> Result<F::Value, Throwable> {
        self.base().read_or_throw(F::NAME, None)
    }
    /// Reads a field that was selected with an alias.
    fn get_alias<F: OutputField<Parent = Self>>(
        &self,
        _field: F,
        alias: &str,
    ) -> Result<Option<<F::Value as OutputValue>::NonNull>, Throwable> {
        self.base().read(F::NAME, Some(alias))
    }
    /// Like [`get_alias`](Self::get_alias), but gives the failure of the field.
    fn get_alias_or_throw<F: OutputField<Parent = Self>>(&self, _field: F, alias: &str) -> Result<F::Value, Throwable> {
        self.base().read_or_throw(F::NAME, Some(alias))
    }
}

/// The error for an object whose type is not one that an interface or union type can have, as far as the module of the
/// generated type knows.
#[doc(hidden)]
pub fn not_a_subtype(type_name: &str, actual: &str) -> Throwable {
    IllegalArgumentException(format!(
        "Expected value to be a subtype of {type_name}, got {actual}. If {actual} is one in the schema, this module was \
         compiled without it"
    )).into()
}

/// Wraps a value of the engine as the generated type `T`. Fails with an `IllegalArgumentException` if it has
/// another object type.
pub fn to_object<T: Object>(context: &Context, object: EngineObjectRef) -> Result<T, Throwable> {
    let actual = &object.object_type().name;
    if actual != T::NAME {
        let message = format!("Expected value with GraphQL type {}, got {actual}", T::NAME);
        return Err(IllegalArgumentException(message).into());
    }
    Ok(T::from_base(ObjectBase::new(context.clone(), object)))
}
