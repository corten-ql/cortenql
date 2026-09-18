// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/ArbIRTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::util::as_int_range;
use crate::arb_ext::as_sequence;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_mapping::ir::IR;

// Kotlin line 40
pub struct ArbIRTest {

}

impl ArbIRTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn generates_scalar_values_backing_data(&self) { todo!("translate CallExpression at Kotlin line 43") }

    pub fn generates_scalar_values_boolean(&self) { todo!("translate CallExpression at Kotlin line 53") }

    pub fn generates_scalar_values_byte(&self) { todo!("translate CallExpression at Kotlin line 61") }

    pub fn generates_scalar_values_date(&self) { todo!("translate CallExpression at Kotlin line 69") }

    pub fn generates_scalar_values_date_time(&self) { todo!("translate CallExpression at Kotlin line 77") }

    pub fn generates_scalar_values_float(&self) { todo!("translate CallExpression at Kotlin line 85") }

    pub fn generates_scalar_values_float_uncoerced(&self) { todo!("translate CallExpression at Kotlin line 93") }

    pub fn generates_scalar_values_id(&self) { todo!("translate CallExpression at Kotlin line 103") }

    pub fn generates_scalar_values_id_with_custom_id_value_gen_factory(&self) { todo!("translate CallExpression at Kotlin line 111") }

    pub fn generates_scalar_values_int(&self) { todo!("translate CallExpression at Kotlin line 128") }

    pub fn generates_scalar_values_json(&self) { todo!("translate CallExpression at Kotlin line 136") }

    pub fn generates_scalar_values_short(&self) { todo!("translate CallExpression at Kotlin line 144") }

    pub fn generates_scalar_values_string(&self) { todo!("translate CallExpression at Kotlin line 152") }

    pub fn generates_scalar_values_time(&self) { todo!("translate CallExpression at Kotlin line 160") }

    pub fn generates_scalar_values_scalar_value_overrides(&self) { todo!("translate CallExpression at Kotlin line 168") }

    pub fn does_not_generate_unsupported_scalar_values(&self) { todo!("translate CallExpression at Kotlin line 180") }

    pub fn generates_list_values(&self) { todo!("translate CallExpression at Kotlin line 201") }

    pub fn generates_list_values_uncoerced(&self) { todo!("translate CallExpression at Kotlin line 209") }

    pub fn generates_list_values_list_value_size(&self) { todo!("translate CallExpression at Kotlin line 219") }

    pub fn generates_list_values_nested_list_values(&self) { todo!("translate CallExpression at Kotlin line 236") }

    pub fn generates_list_values_max_value_depth(&self) { todo!("translate CallExpression at Kotlin line 257") }

    pub fn generates_nullable_values_explicit_null_value_weight(&self) { todo!("translate CallExpression at Kotlin line 271") }

    pub fn generates_interface_values(&self) { todo!("translate CallExpression at Kotlin line 285") }

    pub fn generates_interface_values_no_impls(&self) { todo!("translate CallExpression at Kotlin line 299") }

    pub fn generates_union_values(&self) { todo!("translate CallExpression at Kotlin line 319") }

    pub fn generates_enum_values(&self) { todo!("translate CallExpression at Kotlin line 332") }

    pub fn generates_object_values(&self) { todo!("translate CallExpression at Kotlin line 341") }

    pub fn generates_object_values_typename_value_weight(&self) { todo!("translate CallExpression at Kotlin line 354") }

    pub fn generates_object_values_nested_objects(&self) { todo!("translate CallExpression at Kotlin line 379") }

    pub fn generates_object_values_non_nullable_object_cycles_can_be_generated_without_implicit_null_value_weight(&self) { todo!("translate CallExpression at Kotlin line 396") }

    pub fn generates_object_values_non_nullable_object_cycles_can_be_generated_with_implicit_null_value_weight(&self) { todo!("translate CallExpression at Kotlin line 409") }

    pub fn generates_introspection_objects(&self) { todo!("translate CallExpression at Kotlin line 422") }

    pub fn generates_input_object_values(&self) { todo!("translate CallExpression at Kotlin line 451") }

    pub fn generates_input_object_values_oneof(&self) { todo!("translate CallExpression at Kotlin line 461") }

    pub fn generates_input_object_values_oneof_with_supercritical_branching(&self) { todo!("translate CallExpression at Kotlin line 475") }

    pub fn generates_input_object_values_nested_input_objects(&self) { todo!("translate CallExpression at Kotlin line 505") }

    pub fn generates_input_object_values_unset_fields_when_field_has_default_value(&self) { todo!("translate CallExpression at Kotlin line 519") }

    pub fn arb_object_ir_returns_a_mix_of_input_and_output_objects(&self) { todo!("translate CallExpression at Kotlin line 535") }

    pub fn arb_output_object_ir_returns_output_object_values(&self) { todo!("translate CallExpression at Kotlin line 550") }

    pub fn arb_input_object_ir_returns_input_object_values(&self) { todo!("translate CallExpression at Kotlin line 561") }
}

pub struct ArbIRTest_FromDocumentTests {

}

impl ArbIRTest_FromDocumentTests {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn generates_values_from_document_fragments(&self) { todo!("translate CallExpression at Kotlin line 574") }

    pub fn generates_values_from_document_query(&self) { todo!("translate CallExpression at Kotlin line 588") }

    pub fn generates_values_from_document_mutation(&self) { todo!("translate CallExpression at Kotlin line 598") }

    pub fn generates_values_from_document_unsupported_mutation(&self) { todo!("translate CallExpression at Kotlin line 612") }

    pub fn generates_values_from_document_subscription(&self) { todo!("translate CallExpression at Kotlin line 620") }

    pub fn generates_values_from_document_unsupported_subscription(&self) { todo!("translate CallExpression at Kotlin line 634") }
}

pub struct ArbIRTest_CyclicInputTests {

}

impl ArbIRTest_CyclicInputTests {
    pub fn new() -> Self {
        Self {  }
    }

    fn test(&self, sdl: String, type_name: String, exp_depth: i32) { todo!("translate CallExpression at Kotlin line 648") }

    pub fn nullable_self_recursion(&self) {
        test("input A { a:A }".to_owned());
    }

    pub fn non_nullable_self_recursion_with_list(&self) {
        test("input A { a:[A!]! }".to_owned());
    }

    pub fn non_nullable_co_recursion_with_lists(&self) {
        test(todo!("translate StringTemplateExpression at Kotlin line 677").trim_indent());
    }

    pub fn co_recursive_one_ofs_with_simple_escape(&self) {
        test(todo!("translate StringTemplateExpression at Kotlin line 687").trim_indent(), 4);
    }

    pub fn non_nullable_chain_with_null_escape_greater_than_max_value_depth(&self) {
        test(todo!("translate StringTemplateExpression at Kotlin line 700").trim_indent(), 4);
    }

    pub fn non_nullable_chain_with_list_escape_greater_than_max_value_depth(&self) {
        test(todo!("translate StringTemplateExpression at Kotlin line 714").trim_indent(), 5);
    }
}

pub struct ArbIRTest_TypeCtxTests {
    schema: String,
}

impl ArbIRTest_TypeCtxTests {
    pub fn new() -> Self {
        Self { schema: todo!("translate StringTemplateExpression at Kotlin line 728").trim_indent().as_viaduct_schema.schema }
    }

    pub fn object_traversal(&self) {
        let obj = self.schema.get_object_type("Obj".to_owned());
        let field = obj.get_field("x".to_owned());
        let ctx = TypeCtx::new(obj)::traverse(field);
        assert_eq!(TypeCtx::new(GraphQLInt, field, obj), ctx);
        assert_eq!(vec!["dir".to_owned()], ctx.applied_directives.todo!("translate CallExpression at Kotlin line 746"));
    }

    pub fn input_traversal(&self) {
        let inp = self.schema.get_type_as("Inp".to_owned());
        let field = inp.get_field("x".to_owned());
        let ctx = TypeCtx::new(inp)::traverse(field);
        assert_eq!(TypeCtx::new(GraphQLInt, field, inp), ctx);
        assert_eq!(vec!["dir".to_owned()], ctx.applied_directives.todo!("translate CallExpression at Kotlin line 759"));
    }

    pub fn applied_directives_no_field_in_ctx(&self) {
        assert_eq!(vec![], TypeCtx::new(self.schema.query_type)::applied_directives);
    }

    pub fn applied_directives_no_directives_on_field(&self) {
        assert_eq!(vec![], TypeCtx::new(self.schema.query_type)::traverse(self.schema.query_type.get_field("x".to_owned()))::applied_directives);
    }
}

// Kotlin line 779
pub fn non_nullable() -> GraphQLType { todo!("property initialization at Kotlin line 779") }

// Kotlin line 786
pub fn scalar(receiver: GraphQLSchema, name: String) -> GraphQLScalarType { get_type_as(name) }

// Kotlin line 788
pub fn empty_schema() -> String { "extend type Query { placeholder:Int }".to_owned().as_viaduct_schema }

// Kotlin line 790
pub fn max_depth() -> i32 { todo!("property initialization at Kotlin line 790") }
