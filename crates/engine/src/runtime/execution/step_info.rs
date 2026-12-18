use std::fmt;
use std::sync::{Arc, OnceLock};

use apollo_compiler::ast::{Field, FieldDefinition, Type};
use apollo_compiler::{Name, Node};
use viaduct_errors::throwable::{IllegalStateException, Throwable};
use viaduct_graphql::values_resolver::argument_values;

use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_schema::EngineSchema;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::parameters::ExecutionParameters;

/// Where an execution is: at a field, an item of its list, or the object of a field.
///
/// Upstream this has the merged field too. Here that is only in the execution parameters.
#[derive(Clone)]
pub struct ExecutionStepInfo {
    /// The declared type at first. An abstract type becomes the object type once that is known.
    pub ty: Type,
    pub path: ResultPath,
    pub parent: Option<Arc<ExecutionStepInfo>>,
    /// `None` for the root of an operation.
    field: Option<FieldInfo>,
}

#[derive(Clone)]
struct FieldInfo {
    definition: Node<FieldDefinition>,
    container: GraphQLObjectType,
    arguments: Arc<LazyArguments>,
}

/// The values are only computed if something asks for them.
struct LazyArguments {
    field: Node<Field>,
    schema: EngineSchema,
    variables: Arc<JsonMap>,
    values: OnceLock<Result<Arc<JsonMap>, Throwable>>,
}

impl ExecutionStepInfo {
    pub fn root(object_type: &Name) -> Arc<Self> {
        Arc::new(Self { ty: Type::Named(object_type.clone()), path: ResultPath::root(), parent: None, field: None })
    }

    /// A field of the object that the parameters are for.
    pub fn for_field(
        parameters: &ExecutionParameters,
        container: &GraphQLObjectType,
        field: &CollectedField,
    ) -> Result<Arc<Self>, Throwable> {
        let (type_name, field_name) = (&container.name, field.field_name());
        let definition = parameters.schema().schema().type_field(type_name, field_name);
        let definition = definition
            .map_err(|_| Throwable::message(format!("Unknown field '{field_name}' for type {type_name}")))?;
        Ok(Arc::new(Self {
            ty: definition.ty.clone(),
            path: parameters.path().segment(field.response_key().as_str()),
            parent: Some(parameters.step_info.clone()),
            field: Some(FieldInfo {
                definition: definition.node.clone(),
                container: container.clone(),
                arguments: Arc::new(LazyArguments {
                    field: field.field().field.clone(),
                    schema: parameters.schema().clone(),
                    variables: parameters.coerced_variables.clone(),
                    values: OnceLock::new(),
                }),
            }),
        }))
    }

    /// An item of the list that this is at. graphql-java: `newExecutionStepInfoForListElement`.
    pub fn for_list_item(self: &Arc<Self>, index: usize) -> Result<Arc<Self>, Throwable> {
        let item_type = match &self.ty {
            Type::List(item) | Type::NonNullList(item) => (**item).clone(),
            ty => return Err(illegal_state(format!("Expected a list type, got '{ty}'"))),
        };
        Ok(Arc::new(Self {
            ty: item_type,
            path: self.path.segment(index),
            parent: Some(self.clone()),
            field: self.field.clone(),
        }))
    }

    /// The object of a field, now that its type is known. If null was not allowed, it still is not.
    /// graphql-java: `changeTypeWithPreservedNonNull`.
    pub fn with_object_type(&self, object_type: &Name) -> Arc<Self> {
        let ty = match self.ty.is_non_null() {
            true => Type::NonNullNamed(object_type.clone()),
            false => Type::Named(object_type.clone()),
        };
        Arc::new(Self { ty, ..self.clone() })
    }
    /// The same place, but with a type that can be null.
    pub fn with_nullable_object_type(&self, object_type: &Name) -> Arc<Self> {
        Arc::new(Self { ty: Type::Named(object_type.clone()), ..self.clone() })
    }

    pub fn unwrapped_non_null_type(&self) -> Type {
        self.ty.clone().nullable()
    }
    /// The field that this is at or below. Fails for the root of an operation.
    pub fn field_definition(&self) -> Result<&Node<FieldDefinition>, Throwable> {
        self.field().map(|field| &field.definition)
    }
    /// The type that the field belongs to. Fails for the root of an operation.
    pub fn object_type(&self) -> Result<&GraphQLObjectType, Throwable> {
        self.field().map(|field| &field.container)
    }
    /// The coerced arguments of the field. Empty for the root of an operation.
    pub fn arguments(&self) -> Result<Arc<JsonMap>, Throwable> {
        let Some(field) = &self.field else { return Ok(Arc::default()) };
        let LazyArguments { field: selected, schema, variables, values } = &*field.arguments;
        let definitions = &field.definition.arguments;
        let compute = || argument_values(schema.schema(), definitions, &selected.arguments, variables).map(Arc::new);
        values.get_or_init(compute).clone()
    }
    fn field(&self) -> Result<&FieldInfo, Throwable> {
        self.field.as_ref().ok_or_else(|| illegal_state("The root of an operation is not a field".into()))
    }
}

fn illegal_state(message: String) -> Throwable {
    IllegalStateException(message).into()
}

impl fmt::Debug for ExecutionStepInfo {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "ExecutionStepInfo({}: {})", self.path, self.ty)
    }
}
