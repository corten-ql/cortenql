// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/ValueStringConverter.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub struct ValueStringConverter {

}

impl ValueStringConverter {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn simple_value_to_string(&self, value: Literal) -> String {
        return todo!("translate WhenExpression at Kotlin line 40");
    }

    pub fn string_to_simple_value(&self, encoded_str: String) -> Literal {
        todo!("translate CallExpression at Kotlin line 59");
        let kind_code = encoded_str[0].code;
        let content = encoded_str.substring(1);
        return todo!("translate WhenExpression at Kotlin line 64");
    }

    pub fn value_to_string(&self, value: Literal) -> Option<KotlinAny> {
        return todo!("translate WhenExpression at Kotlin line 104");
    }

    fn depth_of(&self, obj: Option<KotlinAny>) -> i32 {
        return todo!("translate WhenExpression at Kotlin line 139");
    }
}
