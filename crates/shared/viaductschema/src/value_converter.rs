// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/ValueConverter.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 24
pub fn to_viaduct_value(receiver: Value<KotlinAny>) -> Literal { todo!("translate WhenExpression at Kotlin line 28") }

// Kotlin line 42
pub fn to_graph_ql_java_value(receiver: Literal) -> Value<KotlinAny> { todo!("translate WhenExpression at Kotlin line 46") }

// Kotlin line 66
pub struct ValueConverter {

}

impl ValueConverter {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn convert(&self, type_: GraphQLInputType, value_with_state: InputValueWithState) -> Option<Literal> { if value_with_state.is_not_set {
        None;
    } else {
        ValuesResolver::value_to_literal(value_with_state, type_, GraphQLContext::get_default(), Locale::get_default())::to_viaduct_value();
    } }

    pub fn convert(&self, type_: TypeExpr<KotlinAny>, value: Value<KotlinAny>) -> Literal { value.to_viaduct_value() }

    pub fn java_class_for(&self, type_: TypeExpr<KotlinAny>) -> Class<KotlinAny> { todo!("translate WhenExpression at Kotlin line 107") }

    fn scalar_value_class(&self, scalar_name: String) -> Class<Literal> { todo!("translate WhenExpression at Kotlin line 125") }
}
