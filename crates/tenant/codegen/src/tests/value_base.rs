// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/schema/base/ValueBase.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub struct ValueBase {
    pub object_type_name: String,
    pub backing_map: HashMap<String, Option<KotlinAny>>,
    pub all_field_names: HashSet<String>,
}

impl ValueBase {
    pub fn new(object_type_name: String) -> Self {
        Self { object_type_name, backing_map: todo!("derive property at Kotlin line 9"), all_field_names: todo!("derive property at Kotlin line 28") }
    }

    pub async fn resolve_field_internal_only_do_not_use(&self, field_name: String, arguments: FieldArguments, env: Option<DataFetchingEnvironment>) -> Option<KotlinAny> {
        todo!("map exception to Result at Kotlin line 17");
    }

    pub fn get_field_resolver_internal_only_do_not_use(&self, field_name: String, arguments: FieldArguments, env: Option<DataFetchingEnvironment>) -> FieldResolver {
        todo!("map exception to Result at Kotlin line 25");
    }

    pub fn get_field(&self, field_name: String) -> Option<KotlinAny> { self.backing_map[field_name] }

    pub fn hash_code(&self) -> Inferred { self.backing_map.hash_code() }

    pub fn equals(&self, other: Option<KotlinAny>) -> Inferred { if todo!("translate BinaryExpression at Kotlin line 36") {
        true;
    } else { if todo!("translate IsExpression at Kotlin line 38") {
        self.backing_map == other.backing_map;
    } else {
        false;
    } } }
}

pub struct ValueBase_GetFieldResolverException {

}

impl ValueBase_GetFieldResolverException {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ValueBase_ResolveFieldException {

}

impl ValueBase_ResolveFieldException {
    pub fn new() -> Self {
        Self {  }
    }
}
