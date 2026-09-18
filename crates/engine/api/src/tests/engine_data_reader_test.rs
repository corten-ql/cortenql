// Draft only. Source core/engine/api/src/test/kotlin/viaduct/engine/api/EngineDataReaderTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::mocks::MockSchema;
use crate::tests::mocks::create_engine_object_data;

// Kotlin line 13
pub struct EngineDataReaderTest {
    schema: Inferred,
}

impl EngineDataReaderTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 15").trim_indent()) }
    }

    fn mk_data(&self, map: HashMap<String, Option<KotlinAny>>) -> Sync { create_engine_object_data(self.schema.schema.query_type, map) }

    pub fn read_reading_from_empty_path_returns_root_object(&self) { todo!("translate CallExpression at Kotlin line 30") }

    pub fn path_contains_empty_strings(&self) {
        todo!("translate CallExpression at Kotlin line 41");
    }

    pub fn read_read_object_field(&self) { todo!("translate CallExpression at Kotlin line 48") }

    pub fn read_read_null_field_value(&self) { todo!("translate CallExpression at Kotlin line 57") }

    pub fn read_read_terminal_list_value(&self) { todo!("translate CallExpression at Kotlin line 66") }

    pub fn read_traverse_through_null_object(&self) { todo!("translate CallExpression at Kotlin line 76") }

    pub fn read_traverse_through_object(&self) { todo!("translate CallExpression at Kotlin line 86") }

    pub fn read_traverse_through_non_object(&self) { todo!("translate CallExpression at Kotlin line 96") }
}
