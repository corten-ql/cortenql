// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/mocks/MockSelectionSetFactory.kt
use std::collections::{HashMap, HashSet};
use crate::internal_selection_set::InternalSelectionSet;
use crate::selection_set_factory::SelectionSetFactory;
use crate::composite_field::CompositeField;
use crate::field::Field;
use crate::type_::Type;
use crate::field_coordinate::FieldCoordinate;
use crate::selection_set::SelectionSet;
use crate::composite_output::CompositeOutput;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_schema::EngineSchema;

// Kotlin line 17
pub struct MockSelectionSetFactory {
    schema: EngineSchema,
}

impl MockSelectionSetFactory {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema }
    }

    pub fn selections_on<T>(&self, type_: Type<T>, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> SelectionSet<T> {
        return if selections.is_blank() {
            todo!("translate AnnotatedExpression at Kotlin line 57");
        } else {
            MockSelectionSet::new(type_, selections);
        };
    }
}

pub struct MockSelectionSetFactory_MockSelectionSet<T> {
    pub type_: Type<T>,
    selections_string: String,
    field_tokens: HashSet<String>,
}

impl<T> MockSelectionSetFactory_MockSelectionSet<T> {
    pub fn new(type_: Type<T>, selections_string: String) -> Self {
        Self { type_, selections_string, field_tokens: todo!("derive property at Kotlin line 84") }
    }

    pub fn contains<U>(&self, field: Field<U>) -> bool {
        return self.field_tokens.contains(field.name);
    }

    pub fn selected_field_coordinates(&self) -> HashSet<FieldCoordinate> { self.field_tokens.todo!("translate CallExpression at Kotlin line 100") }

    pub fn requests_type<U>(&self, type_: Type<U>) -> bool {
        return true;
    }

    pub fn selection_set_for<U, R>(&self, field: CompositeField<U, R>) -> SelectionSet<R> {
        return MockSelectionSet::new(field.type_, self.selections_string);
    }

    pub fn to_string(&self) -> String { self.selections_string }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 119") { return true };
        if todo!("translate IsExpression at Kotlin line 120") { return false };
        return self.selections_string == other.selections_string && self.type_ == other.type_;
    }

    pub fn hash_code(&self) -> i32 {
        let mut result = self.type_.hash_code();
        result = 31 * result + self.selections_string.hash_code();
        return result;
    }
}

pub struct MockSelectionSetFactory_MockSelectionSet_Companion {
    token_pattern: Inferred,
}

impl MockSelectionSetFactory_MockSelectionSet_Companion {
    pub fn new() -> Self {
        Self { token_pattern: Regex::new("[\\s{}(),:\\[\\]@!]+".to_owned()) }
    }
}
