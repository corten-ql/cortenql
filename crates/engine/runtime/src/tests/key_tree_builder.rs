// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/mat/KeyTreeBuilder.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 7
pub struct KeyTreeBuilder {
    schema: EngineSchema,
    by_type: Inferred,
}

impl KeyTreeBuilder {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema, by_type: HashMap::new() }
    }

    pub fn field(&self, type_name: String, key: Key, build_branch: Inferred) {
        let type_ = check_not_null(self.schema.schema.get_object_type(type_name));
        let branches = self.by_type.todo!("translate CallExpression at Kotlin line 16");
        branches[key] = KeyTreeBuilder::new(self.schema)::also(build_branch);
    }

    pub fn key(&self, name: String, alias: Option<String>, arguments: HashMap<String, Option<KotlinAny>>) -> Key { ObjectEngineResult::Key::new(name, alias, arguments) }

    pub fn build(&self) -> KeyTree { KeyTree::new(self.by_type.todo!("translate CallExpression at Kotlin line 28")) }
}

// Kotlin line 34
pub fn build(receiver: Companion, schema: EngineSchema, build: Inferred) -> KeyTree { KeyTreeBuilder::new(schema)::also(build)::build() }
