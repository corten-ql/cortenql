// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/CreateValueTests.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::internal_context::InternalContext;
use vd_tenant_api::object_base::ObjectBase;
use vd_shared_codegen::names::JavaName;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use vd_shared_viaductschema::tests::utils_062e958d::create_graph_ql_schema;
use vd_shared_viaductschema::tests::utils_062e958d::create_schema;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::backing_data::codegen_included_fields;

// Kotlin line 23
pub struct ObjectA {
    pub context: InternalContext,
    pub engine_object_data: EngineObjectData,
}

impl ObjectA {
    pub fn new(context: InternalContext, engine_object_data: EngineObjectData) -> Self {
        Self { context, engine_object_data }
    }

    pub async fn a(&self) -> i32 {
        return get_strict_internal("a".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 28"), "a".to_owned());
    }
}

// Kotlin line 32
pub struct ObjectB {
    pub context: InternalContext,
    pub engine_object_data: EngineObjectData,
}

impl ObjectB {
    pub fn new(context: InternalContext, engine_object_data: EngineObjectData) -> Self {
        Self { context, engine_object_data }
    }

    pub async fn b(&self) -> ObjectA {
        return get_strict_internal("b".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 37"), "b".to_owned());
    }
}

// Kotlin line 41
pub struct ObjectC {
    pub context: InternalContext,
    pub engine_object_data: EngineObjectData,
}

impl ObjectC {
    pub fn new(context: InternalContext, engine_object_data: EngineObjectData) -> Self {
        Self { context, engine_object_data }
    }

    pub async fn c(&self) -> Vec<Option<Vec<Option<ObjectA>>>> {
        return get_strict_internal("c".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 46"), "c".to_owned());
    }
}

// Kotlin line 50
pub struct CreateValueTests {

}

impl CreateValueTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn has_multiple_values_tests(&self) {
        assert_multiple_values("input Subject { i: Int }".to_owned());
        assert_multiple_values("input Subject { i: [Int]! }".to_owned());
        assert_multiple_values("input Subject { i: Int s: String }".to_owned());
        assert_multiple_values("input Subject { e: E }".to_owned());
        assert_multiple_values("input Subject { i: Int e: E! }".to_owned());
        assert_multiple_values("input IntNest { i: Int } input Subject { n: IntNest }".to_owned());
        assert_multiple_values("input Subject { l: [E!] }".to_owned());
        assert_multiple_values("input Subject { l: [E]! }".to_owned());
        assert_multiple_values("input Subject { l: [Nest!] }".to_owned());
        assert_multiple_values("input Subject { l: [E!]! }".to_owned());
        assert_multiple_values("input Subject { l: [[E!]!]! }".to_owned());
        assert_multiple_values("input Subject { l: [Nest!]! }".to_owned());
        assert_multiple_values("input Subject { l: [[E]!]! }".to_owned());
        assert_multiple_values("input Subject { l: [[E!]]! }".to_owned());
        assert_multiple_values("input Subject { l: [[E!]!] }".to_owned());
        assert_multiple_values("input Subject { l: [[E]]! }".to_owned());
        assert_multiple_values("input Subject { l: [[E]!] }".to_owned());
        assert_multiple_values("input Subject { l: [[E!]] }".to_owned());
    }

    pub fn has_single_value_tests(&self) {
        assert_single_value("input Subject { e: E! }".to_owned());
        assert_single_value("input Subject { e: E!, e1: E! }".to_owned());
        assert_single_value("input Subject { n: Nest! }".to_owned());
        assert_single_value(todo!("translate StringTemplateExpression at Kotlin line 127"));
    }

    pub fn has_infinite_loop(&self) {
        todo!("translate CallExpression at Kotlin line 140");
        let e = todo!("translate CallExpression at Kotlin line 143");
        assert!(Regex::new("r:.*\n.*r1:.*\n.*r2:.*\n.*r3:.*\n.*r1:".to_owned())::contains_match_in(todo!("translate PostfixExpression at Kotlin line 147")));
    }

    pub fn regression_tests(&self) {
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 152");
        assert_eq!(1, result.len());
        assert_null(result[0]);
    }

    pub fn test_create_value_v2(&self) { todo!("translate CallExpression at Kotlin line 159") }

    pub fn test_value_v2_from_generic_value_as_engine_object_data(&self) { todo!("translate CallExpression at Kotlin line 174") }
}

pub struct CreateValueTests_Companion {
    sdl_for_v2: String,
    schema_for_v2: Inferred,
    graphql_schema_for_v2: Inferred,
    def_for_object_b: Inferred,
    def_for_object_c: Inferred,
    class_resolver_for_v2: Inferred,
}

impl CreateValueTests_Companion {
    pub fn new() -> Self {
        Self { sdl_for_v2: todo!("translate StringTemplateExpression at Kotlin line 84").trim_indent(), schema_for_v2: create_schema(self.sdl_for_v2), graphql_schema_for_v2: EngineSchema::new(create_graph_ql_schema(self.sdl_for_v2)), def_for_object_b: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 91"), def_for_object_c: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 92"), class_resolver_for_v2: ClassResolver::from_system_class_loader(JavaName::new("viaduct.tenant.codegen.bytecode.exercise".to_owned())) }
    }

    pub fn mk_def(&self, schema: String) -> Input { todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 54") }

    pub fn assert_multiple_values(&self, schema: String) {
        let def = mk_def(schema);
        assert_false(def.fields.only_one_value());
        let vals = todo!("translate BinaryExpression at Kotlin line 59");
        todo!("translate CallExpression at Kotlin line 67");
    }

    pub fn assert_single_value(&self, schema: String) {
        let def = mk_def(schema);
        assert!(def.fields.only_one_value());
        let vals = todo!("translate BinaryExpression at Kotlin line 73");
        todo!("translate CallExpression at Kotlin line 81");
    }
}
