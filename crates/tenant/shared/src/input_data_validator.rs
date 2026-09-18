// Draft only. Source core/tenant/shared/src/main/kotlin/viaduct/tenant/runtime/jvm/InputDataValidator.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 10
pub struct InputDataValidator {

}

impl InputDataValidator {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn validate_one_of(&self, type_name: String, data: HashMap<String, Option<KotlinAny>>) {
        todo!("translate CallExpression at Kotlin line 21");
        let only = data.entries.first();
        todo!("translate CallExpression at Kotlin line 25");
    }

    pub fn validate_fields(&self, type_: GraphQLInputObjectType, data: HashMap<String, Option<KotlinAny>>, path: String) {
        if type_.is_one_of {
            validate_one_of(path, data.todo!("translate CallExpression at Kotlin line 37"));
        };
        type_.fields.todo!("translate CallExpression at Kotlin line 39");
    }

    pub fn validate_and_copy(&self, type_: GraphQLInputObjectType, data: HashMap<String, Option<KotlinAny>>, adapter: InputDataAdapter) -> HashMap<String, Option<KotlinAny>> { copy_input(type_, data, type_.name, adapter) }

    fn copy_input(&self, type_: GraphQLInputObjectType, data: HashMap<String, Option<KotlinAny>>, path: String, adapter: InputDataAdapter) -> HashMap<String, Option<KotlinAny>> {
        validate_fields(type_, data, path);
        return Collections::unmodifiable_map(data.todo!("translate CallExpression at Kotlin line 66"));
    }

    fn copy_value(&self, type_: GraphQLType, value: Option<KotlinAny>, path: String, adapter: InputDataAdapter) -> Option<KotlinAny> {
        if value == None {
            todo!("translate CallExpression at Kotlin line 81");
            return None;
        };
        return todo!("translate WhenExpression at Kotlin line 86");
    }
}

pub trait InputDataValidator_InputDataAdapter {
    fn input_data_or_null(&self, value: KotlinAny) -> Option<HashMap<String, Option<KotlinAny>>>;
}
