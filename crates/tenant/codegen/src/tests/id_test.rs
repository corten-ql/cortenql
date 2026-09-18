// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/config/IdTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::utils::field;
use crate::tests::utils::typedef;

// Kotlin line 12
pub struct IdTest {
    pub extra_sdl: String,
}

impl IdTest {
    pub fn new() -> Self {
        Self { extra_sdl: todo!("translate StringTemplateExpression at Kotlin line 14").trim_indent() }
    }

    pub fn my_with_schema(&self, sdl: String, block: Inferred) -> Inferred { WithSchema::new("pkg".to_owned(), self.extra_sdl + sdl)::block() }

    pub fn global_id(&self, type_name: String) -> String { todo!("translate StringTemplateExpression at Kotlin line 24") }

    pub fn global_out_id(&self, type_name: String) -> String { todo!("translate StringTemplateExpression at Kotlin line 26") }

    pub fn check(&self, type_name: String, field_name: String, expected_reg: String, expected_in: Option<String>) {
        let field = schema.field(type_name, field_name);
        field.assert_kotlin_type_string(expected_reg, pkg_name, base_type_mapper);
        field.assert_kotlin_type_string(expected_in.unwrap_or_else(|| expected_reg), pkg_name, true, base_type_mapper);
    }

    pub fn type_def_is_id(&self) {
        todo!("translate CallExpression at Kotlin line 41");
    }

    pub fn modern_behavior_in_oss(&self) {
        todo!("translate CallExpression at Kotlin line 54");
    }

    pub fn modern_bare(&self) {
        todo!("translate CallExpression at Kotlin line 79");
    }

    pub fn modern_node(&self) {
        todo!("translate CallExpression at Kotlin line 86");
    }

    pub fn modern_node_interface(&self) {
        todo!("translate CallExpression at Kotlin line 93");
    }

    pub fn modern_node_object(&self) {
        todo!("translate CallExpression at Kotlin line 111");
    }

    pub fn modern_nulls_and_lists(&self) {
        todo!("translate CallExpression at Kotlin line 128");
    }

    pub fn modern_input(&self) {
        todo!("translate CallExpression at Kotlin line 173");
    }

    pub fn modern_field_arguments(&self) {
        todo!("translate CallExpression at Kotlin line 193");
    }

    pub fn modern_grt_name_for_id_param(&self) {
        todo!("translate CallExpression at Kotlin line 217");
    }

    pub fn id_of_with_non_existent_type_throws(&self) {
        todo!("translate CallExpression at Kotlin line 235");
    }

    pub fn id_of_with_non_node_type_throws(&self) {
        todo!("translate CallExpression at Kotlin line 247");
    }
}
