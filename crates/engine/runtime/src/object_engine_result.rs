// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/result/ObjectEngineResult.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub trait ObjectEngineResult {
    fn type_(&self) -> GraphQLObjectType;
    async fn fetch(&self, key: Key, slot_no: i32) -> Option<KotlinAny>;
}

pub struct ObjectEngineResult_Key {
    pub name: String,
    pub alias: Option<String>,
    pub arguments: HashMap<String, Option<KotlinAny>>,
    pub response_key: String,
}

impl ObjectEngineResult_Key {
    pub fn new(name: String, alias: Option<String>, arguments: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { name, alias, arguments, response_key: todo!("derive property at Kotlin line 18") }
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> bool {
        if todo!("translate BinaryExpression at Kotlin line 44") { return true };
        if java_class != todo!("translate SafeQualifiedExpression at Kotlin line 45") { return false };
        todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 47");
        if self.name != other.name { return false };
        if self.alias != other.alias { return false };
        if self.arguments != other.arguments { return false };
        return true;
    }

    pub fn hash_code(&self) -> i32 {
        let mut result = self.name.hash_code();
        result = 31 * result + (todo!("translate SafeQualifiedExpression at Kotlin line 58").unwrap_or_else(|| 0));
        result = 31 * result + self.arguments.hash_code();
        return result;
    }

    pub fn to_string(&self) -> String {
        return todo!("translate StringTemplateExpression at Kotlin line 64");
    }
}

pub struct ObjectEngineResult_Key_Companion {

}

impl ObjectEngineResult_Key_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, name: String, alias: Option<String>, arguments: HashMap<String, Option<KotlinAny>>) -> Key { Key::new(name, todo!("translate SafeQualifiedExpression at Kotlin line 38"), arguments) }
}
