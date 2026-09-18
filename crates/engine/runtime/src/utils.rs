// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/Utils.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::variables_resolver::FromFieldVariablesResolver;
use vd_engine_api::variables_resolver::Validated;
use vd_engine_api::variables_resolver::VariablesResolver;
use vd_shared_graphql::value_extensions::VariableUsageInfo;

// Kotlin line 14
#[derive(Debug, Clone, PartialEq)]
pub struct Type {
    pub type_: GraphQLType,
    pub properties: HashSet<Property>,
    pub unwrap_if_non_null: Type,
    pub unwrap_if_list: Type,
    pub is_non_null: bool,
    pub is_list: bool,
    pub effectively_nullable: bool,
}

impl Type {
    pub fn new(type_: GraphQLType, properties: HashSet<Property>) -> Self {
        Self { type_, properties, unwrap_if_non_null: todo!("derive property at Kotlin line 26"), unwrap_if_list: todo!("derive property at Kotlin line 29"), is_non_null: todo!("derive property at Kotlin line 32"), is_list: todo!("derive property at Kotlin line 35"), effectively_nullable: GraphQLTypeUtil::is_nullable(type_) || todo!("translate BinaryExpression at Kotlin line 47") }
    }

    pub fn plus(&self, property: Property) -> Type { copy(self.properties + property) }

    pub fn minus(&self, property: Property) -> Type { copy(self.properties - property) }

    fn unwrap_one(&self) -> Type { copy(GraphQLTypeUtil::unwrap_one_as(self.type_)) }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Type_Property {
    NullableTraversalPath,
    HasDefault
}

pub struct Type_Companion {

}

impl Type_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, usage: VariableUsageInfo) -> Type {
        let mut t = Type::new(usage.type_);
        if usage.has_default_value { t += Property::has_default };
        return t;
    }
}

// Kotlin line 58
pub fn is_listish() -> bool { todo!("property initialization at Kotlin line 58") }

// Kotlin line 66
pub fn are_types_compatible(location_type: Type, variable_type: Type) -> bool { todo!("translate WhenExpression at Kotlin line 76") }

// Kotlin line 113
pub fn as_from_field_variables_resolver(receiver: VariablesResolver) -> Option<FromFieldVariablesResolver> { todo!("translate WhenExpression at Kotlin line 114") }
