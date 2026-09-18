// Draft only. Source core/tenant/runtime/src/main/kotlin/viaduct/tenant/runtime/select/SelectionSetImpl.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::engine_selection_set_provider::EngineSelectionSetProvider;
use vd_tenant_api::internal_selection_set::InternalSelectionSet;
use vd_tenant_api::composite_field::CompositeField;
use vd_tenant_api::field::Field;
use vd_tenant_api::type_::Type;
use vd_tenant_api::field_coordinate::FieldCoordinate;
use vd_tenant_api::selection_set::SelectionSet;
use vd_tenant_api::composite_output::CompositeOutput;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_engine_api::engine_selection_set::EngineSelectionSet;

// Kotlin line 17
pub trait SelectionSetImpl<T> {
    fn type_(&self) -> Type<T>;
    fn engine_selection_set(&self) -> EngineSelectionSet;
    fn structure(&self) -> Inferred;
    fn selected_field_coordinates(&self) -> HashSet<FieldCoordinate> { self.engine_selection_set.selections().todo!("translate CallExpression at Kotlin line 29") }
    fn contains<U>(&self, field: Field<U>) -> bool { self.engine_selection_set.contains_field(field.containing_type.name, field.name) }
    fn requests_type<U>(&self, type_: Type<U>) -> bool { self.engine_selection_set.requests_type(type_.name) }
    fn selection_set_for<U, R>(&self, field: CompositeField<U, R>) -> SelectionSet<R> { SelectionSetImpl::new(field.type_, self.engine_selection_set.selection_set_for_field(field.containing_type.name, field.name)) }
    fn equals(&self, other: Option<KotlinAny>) -> bool { todo!("translate BinaryExpression at Kotlin line 44") || todo!("translate IsExpression at Kotlin line 45") && self.structure == other.structure }
    fn hash_code(&self) -> i32 { self.structure.hash_code() }
    fn to_string(&self) -> String { format!("SelectionSetImpl(type={}, engineSelectionSet={})", self.type_, self.engine_selection_set) }
}

// Kotlin line 53
#[derive(Debug, Clone, PartialEq)]
pub struct SelectionStructure {
    pub type_: String,
    pub requested_types: HashSet<String>,
    pub fields: HashSet<FieldStructure>,
}

impl SelectionStructure {
    pub fn new(type_: String, requested_types: HashSet<String>, fields: HashSet<FieldStructure>) -> Self {
        Self { type_, requested_types, fields }
    }
}

// Kotlin line 59
#[derive(Debug, Clone, PartialEq)]
pub struct FieldStructure {
    pub type_condition: String,
    pub field_name: String,
    pub selections: Option<SelectionStructure>,
}

impl FieldStructure {
    pub fn new(type_condition: String, field_name: String, selections: Option<SelectionStructure>) -> Self {
        Self { type_condition, field_name, selections }
    }
}

// Kotlin line 65
fn structure(receiver: EngineSelectionSet) -> SelectionStructure {
    let fields = selections().todo!("translate CallExpression at Kotlin line 67");
    let traversable_fields = traversable_selections().todo!("translate CallExpression at Kotlin line 71");
    let current_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 74");
    let requested_types = schema.schema.all_types_as_list.as_sequence().filter_is_instance().todo!("translate CallExpression at Kotlin line 79").todo!("translate CallExpression at Kotlin line 80").todo!("translate CallExpression at Kotlin line 81");
    return SelectionStructure::new(type_, requested_types, fields.todo!("translate CallExpression at Kotlin line 87"));
}
