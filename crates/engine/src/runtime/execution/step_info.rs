//! Where an execution is in the response: the path, the type and the field.
//!
//! `ExecutionParameters` hold one `ExecutionStepInfo`, and replace it when the execution goes to a
//! field, a list item or the object of a field. The steps link back to their parents up to the root.
use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, LazyLock, Mutex, OnceLock, PoisonError};

use apollo_compiler::ast::{Field, FieldDefinition, Type};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::{IllegalStateException, Throwable};
use cortenql_graphql::values_resolver::{argument_values, NonNullableValueCoercedAsNullException};

use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_selection_set::EngineSelectionSet;
use crate::api::result_path::ResultPath;
use crate::api::JsonMap;
use crate::runtime::execution::collect_fields::CollectedField;
use crate::runtime::execution::parameters::ExecutionParameters;
use crate::runtime::query_plan::QueryPlan;
use crate::runtime::value::Outcome;

/// Where an execution is: at a field, an item of its list, or the object of a field.
///
/// Upstream this has the merged field too. Here that is only in the execution parameters.
#[derive(Clone)]
pub struct ExecutionStepInfo {
    /// The declared type at first. An abstract type becomes the object type once that is known.
    pub ty: Type,
    /// The path of this place in the response.
    pub path: ResultPath,
    /// The step that this one was made from. A list item has the list as parent, and a field has the
    /// step of its object. `None` for the root of an operation.
    pub parent: Option<Arc<ExecutionStepInfo>>,
    /// `None` for the root of an operation. The items of a list and their objects share that of the field.
    field: Option<Arc<FieldInfo>>,
}

/// The field that a step is at or below.
#[derive(Clone)]
struct FieldInfo {
    /// The definition of the field in the schema.
    definition: Node<FieldDefinition>,
    /// The object type that the field is executed on.
    container: GraphQLObjectType,
    /// `None` if the schema declares no arguments for the field.
    arguments: Option<Arc<LazyArguments>>,
}

/// For an input object that lacks a required field that the client cannot see. The client does not get the name of it.
pub const HIDDEN_FIELD_IS_REQUIRED: &str =
    "An input object cannot be used, because its type has a required field that is not in this schema";

/// The arguments of a field. The values are only computed if something asks for them.
struct LazyArguments {
    /// The selection with the arguments as the operation has them.
    field: Node<Field>,
    schema: EngineSchema,
    /// What the client sees of the schema.
    scoped_schema: EngineSchema,
    /// The variables that the arguments can refer to.
    variables: Arc<JsonMap>,
    /// The coerced values, or the failure to coerce them, once computed.
    values: OnceLock<Result<Arc<JsonMap>, Throwable>>,
}

/// The arguments of the fields that a plan selects. All objects of a type share those of a field: a list can have
/// thousands of objects, and a request can have megabytes of arguments.
#[derive(Default)]
pub struct SharedArguments {
    fields: Mutex<HashMap<(usize, Name), Arc<LazyArguments>>>,
    /// What the resolvers and access checks of these fields require, by the address of its plan and of the arguments.
    required: Mutex<HashMap<(usize, usize), Arc<SharedVariables>>>,
}
/// Variables of required selections that only depend on the arguments of the field, with what follows from them.
pub struct SharedVariables {
    /// Kept so that no others can get their address.
    _of: Arc<JsonMap>,
    /// The values of the variables, or the failure to coerce them.
    pub variables: Outcome<Arc<JsonMap>>,
    /// The required selections with these values.
    pub selections: OnceLock<Outcome<Arc<dyn EngineSelectionSet>>>,
    /// The arguments of the fields in the required selections.
    arguments: Arc<SharedArguments>,
}
impl SharedArguments {
    /// The variables of a plan that requires something for a field with these arguments. `compute` gives `None` if
    /// they depend on more than the arguments, so that each object has its own.
    pub fn variables_of(
        &self,
        plan: &QueryPlan,
        arguments: &Arc<JsonMap>,
        compute: impl FnOnce() -> Option<Outcome<JsonMap>>,
    ) -> Option<Arc<SharedVariables>> {
        let key = (std::ptr::from_ref(plan).addr(), Arc::as_ptr(arguments).addr());
        let mut all = self.required.lock().unwrap_or_else(PoisonError::into_inner);
        if let Some(known) = all.get(&key) {
            return Some(known.clone());
        }
        let shared = Arc::new(SharedVariables {
            _of: arguments.clone(),
            variables: compute()?.map(Arc::new),
            selections: OnceLock::new(),
            arguments: Arc::default(),
        });
        all.insert(key, shared.clone());
        Some(shared)
    }
    /// The arguments in a child plan with these variables. New ones if the variables are not shared.
    pub fn of_child(&self, plan: &QueryPlan, arguments: &Arc<JsonMap>, variables: &Arc<JsonMap>) -> Arc<Self> {
        let shared = self.variables_of(plan, arguments, || None);
        let shared = shared.filter(|it| it.variables.as_ref().is_ok_and(|known| Arc::ptr_eq(known, variables)));
        shared.map(|shared| shared.arguments.clone()).unwrap_or_default()
    }
    fn get_or_insert(
        &self,
        selected: &Node<Field>,
        type_name: &Name,
        new: impl FnOnce() -> LazyArguments,
    ) -> Arc<LazyArguments> {
        // The arguments keep the selection, so no other one can get its address.
        let key = (std::ptr::from_ref::<Field>(selected).addr(), type_name.clone());
        let mut all = self.fields.lock().unwrap_or_else(PoisonError::into_inner);
        all.entry(key).or_insert_with(|| Arc::new(new())).clone()
    }
}

impl ExecutionStepInfo {
    /// The root of an operation or of a plan on the query type: the empty path, with no field.
    pub fn root(object_type: &Name) -> Arc<Self> {
        Arc::new(Self { ty: Type::Named(object_type.clone()), path: ResultPath::root(), parent: None, field: None })
    }

    /// A field of the object that the parameters are for. `container` is the type of that object.
    /// Fails if the type has no such field.
    pub fn for_field(
        parameters: &ExecutionParameters,
        container: &GraphQLObjectType,
        field: &CollectedField,
    ) -> Result<Arc<Self>, Throwable> {
        let (type_name, field_name) = (&container.name, field.field_name());
        let definition = parameters.schema().schema().type_field(type_name, field_name);
        let definition =
            definition.map_err(|_| Throwable::message(format!("Unknown field '{field_name}' for type {type_name}")))?;
        // Most fields of a response have no arguments, so this is worth a check.
        let arguments = (!definition.arguments.is_empty()).then(|| {
            let selected = &field.field().field;
            let new = || LazyArguments {
                field: selected.clone(),
                schema: parameters.schema().clone(),
                scoped_schema: parameters.request.scoped_schema.clone(),
                variables: parameters.plan.coerced_variables.clone(),
                values: OnceLock::new(),
            };
            parameters.plan.arguments.get_or_insert(selected, type_name, new)
        });
        Ok(Arc::new(Self {
            ty: definition.ty.clone(),
            path: parameters.path().segment(field.response_key().as_str()),
            parent: Some(parameters.step_info.clone()),
            field: Some(Arc::new(FieldInfo {
                definition: definition.node.clone(),
                container: container.clone(),
                arguments,
            })),
        }))
    }

    /// An item of the list that this is at. Fails if the type here is not a list.
    /// graphql-java: `newExecutionStepInfoForListElement`.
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

    /// The type here, without the outermost non-null.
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
    /// The coerced arguments of the field. Empty for a field without arguments and for the root of an operation.
    /// Computed at the first call and kept; fails each time if they cannot be coerced.
    pub fn arguments(&self) -> Result<Arc<JsonMap>, Throwable> {
        static NONE: LazyLock<Arc<JsonMap>> = LazyLock::new(Arc::default);
        let Some(field) = &self.field else { return Ok(NONE.clone()) };
        let Some(arguments) = &field.arguments else { return Ok(NONE.clone()) };
        let LazyArguments { field: selected, schema, scoped_schema, variables, values } = &**arguments;
        let coerce = |schema: &EngineSchema| {
            argument_values(schema.schema(), &field.definition.arguments, &selected.arguments, variables)
        };
        let compute = || match coerce(schema) {
            Err(failure) if failure.is::<NonNullableValueCoercedAsNullException>() && coerce(scoped_schema).is_ok() => {
                Err(NonNullableValueCoercedAsNullException(HIDDEN_FIELD_IS_REQUIRED.into()).into())
            }
            arguments => arguments.map(Arc::new),
        };
        values.get_or_init(compute).clone()
    }
    fn field(&self) -> Result<&FieldInfo, Throwable> {
        self.field.as_deref().ok_or_else(|| illegal_state("The root of an operation is not a field".into()))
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
