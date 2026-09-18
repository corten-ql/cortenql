// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/GraphQLTypesTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use crate::config::CompoundingWeight;
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::arb_ext::non_empty;

// Kotlin line 34
pub struct GraphQLTypesTest {
    minimal_config: Inferred,
    nested_interface_config: Inferred,
}

impl GraphQLTypesTest {
    pub fn new() -> Self {
        Self { minimal_config: Config::default + (todo!("translate BinaryExpression at Kotlin line 41")) + (todo!("translate BinaryExpression at Kotlin line 42")) + (todo!("translate BinaryExpression at Kotlin line 43")) + (todo!("translate BinaryExpression at Kotlin line 44")) + (todo!("translate BinaryExpression at Kotlin line 45")) + (todo!("translate BinaryExpression at Kotlin line 46")) + (todo!("translate BinaryExpression at Kotlin line 47")) + (todo!("translate BinaryExpression at Kotlin line 48")) + (todo!("translate BinaryExpression at Kotlin line 49")) + (todo!("translate BinaryExpression at Kotlin line 50")) + (todo!("translate BinaryExpression at Kotlin line 51")) + (todo!("translate BinaryExpression at Kotlin line 52")) + (todo!("translate BinaryExpression at Kotlin line 53")) + (todo!("translate BinaryExpression at Kotlin line 54")) + (todo!("translate BinaryExpression at Kotlin line 55")) + (todo!("translate BinaryExpression at Kotlin line 56")) + (todo!("translate BinaryExpression at Kotlin line 57")) + (todo!("translate BinaryExpression at Kotlin line 58")), nested_interface_config: self.minimal_config + (todo!("translate BinaryExpression at Kotlin line 438")) + (todo!("translate BinaryExpression at Kotlin line 439")) + (todo!("translate BinaryExpression at Kotlin line 440")) }
    }

    fn mk_gen(&self, cfg: Config, names: GraphQLNames, random: RandomSource) -> GraphQLTypesGen { GraphQLTypesGen::new(cfg, names, random) }

    fn compounding_weight(&self, weights: Vec<f64>, max: IntRange) -> Arb<CompoundingWeight> { Arb::pair(Arb::of(weights), Arb::int(max))::todo!("translate CallExpression at Kotlin line 72") }

    pub fn graph_ql_types_gen_gen_directives(&self) { todo!("translate CallExpression at Kotlin line 76") }

    pub fn graph_ql_types_gen_directive_is_repeatable(&self) { todo!("translate CallExpression at Kotlin line 94") }

    pub fn graph_ql_types_gen_list_type_weight_and_non_nullable_type_weight(&self) { todo!("translate CallExpression at Kotlin line 109") }

    pub fn graph_ql_types_gen_gen_description(&self) { todo!("translate CallExpression at Kotlin line 156") }

    pub fn graph_ql_types_field_argument_weight(&self) { todo!("translate CallExpression at Kotlin line 172") }

    pub fn graph_ql_types_include_builtin_scalars(&self) { todo!("translate CallExpression at Kotlin line 200") }

    pub fn graph_ql_types_include_builtin_directives(&self) { todo!("translate CallExpression at Kotlin line 224") }

    pub fn graph_ql_types_directive_has_args(&self) { todo!("translate CallExpression at Kotlin line 249") }

    pub fn graph_ql_types_field_name_length(&self) { todo!("translate CallExpression at Kotlin line 278") }

    pub fn graph_ql_types_input_object_type_size(&self) { todo!("translate CallExpression at Kotlin line 308") }

    pub fn graph_ql_types_one_of_type_weight(&self) { todo!("translate CallExpression at Kotlin line 328") }

    pub fn graph_ql_types_enum_values_use_their_names_as_backing_values(&self) { todo!("translate CallExpression at Kotlin line 349") }

    pub fn graph_ql_types_interface_type_size(&self) { todo!("translate CallExpression at Kotlin line 363") }

    pub fn graph_ql_types_object_type_size(&self) { todo!("translate CallExpression at Kotlin line 383") }

    pub fn graph_ql_types_object_implements_interface(&self) { todo!("translate CallExpression at Kotlin line 403") }

    pub fn graph_ql_types_max_interface_nesting_depth(&self) { todo!("translate CallExpression at Kotlin line 444") }

    pub fn graph_ql_types_max_interface_nesting_depth_is_unbounded_by_default(&self) { todo!("translate CallExpression at Kotlin line 463") }

    pub fn graph_ql_types_union_type_size(&self) { todo!("translate CallExpression at Kotlin line 476") }

    pub fn graph_ql_types_resolve_present_references(&self) { todo!("translate CallExpression at Kotlin line 498") }

    pub fn graph_ql_types_resolve_missing_references(&self) { todo!("translate CallExpression at Kotlin line 520") }

    pub fn graph_ql_types_generates_escape_fields_for_inputs(&self) { todo!("translate CallExpression at Kotlin line 542") }

    pub fn graph_ql_types_generates_escape_fields_for_one_of_inputs(&self) { todo!("translate CallExpression at Kotlin line 554") }

    pub fn graph_ql_types_include_types(&self) { todo!("translate CallExpression at Kotlin line 572") }

    pub fn graph_ql_types_gen_interface_stubs_if_needed(&self) { todo!("translate CallExpression at Kotlin line 585") }

    pub fn graph_ql_types_field_names_on_the_same_type_never_differ_only_by_case(&self) { todo!("translate CallExpression at Kotlin line 597") }
}

// Kotlin line 615
fn nesting_depth(receiver: GraphQLInterfaceType) -> i32 { interfaces.filter_is_instance().todo!("translate CallExpression at Kotlin line 616").unwrap_or_else(|| 0) }

// Kotlin line 618
pub fn list_somewhere() -> bool { todo!("property initialization at Kotlin line 618") }
