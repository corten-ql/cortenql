// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/schema/base/ViaductGeneratedObject.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct ResolveFieldWithPolicyCheckInternalOnlyDoNotUseException {

}

impl ResolveFieldWithPolicyCheckInternalOnlyDoNotUseException {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 7
pub struct GetFieldResolverInternalOnlyDoNotUseException {

}

impl GetFieldResolverInternalOnlyDoNotUseException {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 9
pub struct GetFieldInputTypeParserInternalOnlyDoNotUseException {

}

impl GetFieldInputTypeParserInternalOnlyDoNotUseException {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 11
pub struct ViaductGeneratedObjectLoadException {

}

impl ViaductGeneratedObjectLoadException {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 13
pub trait ViaductGeneratedObject {
    fn source_for_derived_fields(&self) -> KotlinAny { self }
    fn get_graph_ql_name(&self) -> String;
    fn get_field_resolver_internal_only_do_not_use(&self, field_name: String, arguments: FieldArguments, env: Option<DataFetchingEnvironment>) -> FieldResolver {
        todo!("map exception to Result at Kotlin line 23");
    }
    fn get_field_input_type_parser_internal_only_do_not_use(&self, field_name: String, arguments: FieldArguments) -> Box<dyn Fn() -> Option<ViaductInputType>> { todo!("translate LambdaExpression at Kotlin line 30") }
}

// Kotlin line 35
pub struct FieldResolver {

}

impl FieldResolver {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 37
pub struct FieldArguments {
    pub values: HashMap<String, Option<KotlinAny>>,
}

impl FieldArguments {
    pub fn new(values: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { values }
    }
}
