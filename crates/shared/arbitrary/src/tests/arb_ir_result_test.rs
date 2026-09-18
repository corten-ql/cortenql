// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/ArbIRResultTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use crate::util::as_int_range;
use vd_shared_mapping::ir::IR;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 33
pub struct ArbIRResultTest {
    minimal_schema: String,
    config: Inferred,
    scalars: Inferred,
    is_non_null: bool,
}

impl ArbIRResultTest {
    pub fn new() -> Self {
        Self { minimal_schema: "extend type Query { x:Int }".to_owned().as_viaduct_schema, config: todo!("translate CallExpression at Kotlin line 36"), scalars: Arb::of(builtin_scalars.values), is_non_null: todo!("derive property at Kotlin line 53") }
    }

    async fn maybe_non_null(&self, type_: GraphQLOutputType) -> GraphQLOutputType { type_.todo!("translate CallExpression at Kotlin line 45") }

    fn parse_selections(&self, fragment_string: String) -> SelectionSet { Parser::parse(fragment_string)::get_first_definition_of_type(todo!("translate ClassLiteralExpression at Kotlin line 58").java)::get()::selection_set }

    pub fn ir_scalar(&self) { todo!("translate CallExpression at Kotlin line 64") }

    pub fn ir_id_scalars(&self) { todo!("translate CallExpression at Kotlin line 88") }

    pub fn ir_list(&self) { todo!("translate CallExpression at Kotlin line 146") }

    pub fn ir_enum(&self) { todo!("translate CallExpression at Kotlin line 194") }

    pub fn ir_object(&self) { todo!("translate CallExpression at Kotlin line 223") }

    pub fn ir_union(&self) { todo!("translate CallExpression at Kotlin line 279") }

    pub fn ir_interface(&self) { todo!("translate CallExpression at Kotlin line 333") }

    pub fn ir_aliases(&self) { todo!("translate CallExpression at Kotlin line 387") }

    pub fn ir_inline_fragment(&self) { todo!("translate CallExpression at Kotlin line 409") }

    pub fn ir_field_adjacent_to_inline_fragment(&self) { todo!("translate CallExpression at Kotlin line 445") }

    pub fn ir___typename_on_object(&self) { todo!("translate CallExpression at Kotlin line 486") }

    pub fn ir___typename_on_union(&self) { todo!("translate CallExpression at Kotlin line 505") }

    pub fn ir___typename_on_interface(&self) { todo!("translate CallExpression at Kotlin line 532") }

    pub fn ir___typename_on_list_value(&self) { todo!("translate CallExpression at Kotlin line 559") }

    pub fn ir_inline_fragment_without_type_condition(&self) { todo!("translate CallExpression at Kotlin line 588") }

    pub fn ir_fragment_spread(&self) { todo!("translate CallExpression at Kotlin line 621") }

    pub fn selected_type_bias_union(&self) { todo!("translate CallExpression at Kotlin line 650") }
}
