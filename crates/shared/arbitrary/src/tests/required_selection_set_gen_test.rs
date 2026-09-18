// Draft only. Source core/shared/arbitrary/src/test/kotlin/viaduct/arbitrary/graphql/RequiredSelectionSetGenTest.kt
use std::collections::{HashMap, HashSet};
use crate::config::CompoundingWeight;
use crate::config::Config;
use crate::tests::kotest_property_base::KotestPropertyBase;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_runtime::required_selection_set_registry::RequiredSelectionSetRegistry;
use vd_engine_runtime::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
use vd_engine_runtime::engine_selection_set_extensions_oss::all_coords;
use vd_engine_runtime::engine_selection_set_extensions_oss::reachable_objects;
use vd_engine_runtime::required_selections_are_acyclic::RequiredSelectionsAreAcyclic;
use vd_engine_runtime::executor_validator::RequiredSelectionsValidationCtx;
use vd_shared_graphql::graph_ql_oss_extensions::all_children_of_type;

// Kotlin line 32
pub struct RequiredSelectionSetGenTest {

}

impl RequiredSelectionSetGenTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn generator_excludes_defer_and_preserves_existing_directive_bans(&self) {
        let schema = "type Foo { x: Int @resolver, y: Int }".to_owned().as_viaduct_schema;
        todo!("translate ForExpression at Kotlin line 37");
    }

    pub fn generator_does_not_generate_interface_mediated_cycles(&self) { todo!("translate CallExpression at Kotlin line 66") }

    pub fn generator_does_not_produce_cycles_through_abstract_type_expansion(&self) { todo!("translate CallExpression at Kotlin line 102") }

    pub fn generated_dependencies_precede_their_owner(&self) { todo!("translate CallExpression at Kotlin line 152") }

    pub fn generator_selects_through_parent_fields_for_resolvers_but_never_for_checkers(&self) {
        let schema = todo!("translate StringTemplateExpression at Kotlin line 206").trim_indent().as_viaduct_schema;
        let cfg = Config::default + (todo!("translate BinaryExpression at Kotlin line 213")) + (todo!("translate BinaryExpression at Kotlin line 214")) + (todo!("translate BinaryExpression at Kotlin line 215"));
        let factory = EngineSelectionSetFactoryImpl::new(schema);
        todo!("translate NamedFunction at Kotlin line 218");
        assert!(count_selecting_parent(false) > 0, "no RSS generated for Bar.y selected through Bar.parent, so parent traversal is unreachable".to_owned());
        assert_eq!(0, count_selecting_parent(true));
    }

    pub fn no_selectable_dependencies_returns_null(&self) {
        let schema = "extend type Query { x:Int @resolver }".to_owned().as_viaduct_schema;
        let cfg = Config::default + (todo!("translate BinaryExpression at Kotlin line 241")) + (todo!("translate BinaryExpression at Kotlin line 242"));
        let gen_ = RequiredSelectionSetGen::new(ViaductGenEnv::new(schema, cfg, random_source));
        assert_null(gen_.gen_(todo!("translate BinaryExpression at Kotlin line 247"), "Query".to_owned(), false, 0));
    }

    fn dependencies(&self, schema: EngineSchema) -> HashSet<TypeOrFieldCoordinate> {
        let factory = EngineSelectionSetFactoryImpl::new(schema);
        return todo!("translate CallExpression at Kotlin line 257");
    }

    fn required_selection_set_registry(&self, entries: (TypeOrFieldCoordinate, RequiredSelectionSet)) -> RequiredSelectionSetRegistry { todo!("translate ObjectLiteralExpression at Kotlin line 268") }
}
