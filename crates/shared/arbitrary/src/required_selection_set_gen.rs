// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/RequiredSelectionSetGen.kt
use std::collections::{HashMap, HashSet};
use crate::random_source_ext::sample_weight;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_shared_graphql::parsed_selections::ParsedSelections;
use vd_shared_graphql::graph_ql_oss_extensions::is_parent_field;

// Kotlin line 25
pub trait RequiredSelectionSetGen {
    fn gen_(&self, tfc: TypeOrFieldCoordinate, type_condition: String, for_checker: bool, depth: i32, variable_name_prefix: String) -> Option<RequiredSelectionSet>;
}

pub struct RequiredSelectionSetGen_Companion {

}

impl RequiredSelectionSetGen_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn invoke(&self, env: ViaductGenEnv) -> RequiredSelectionSetGen { RequiredSelectionSetGenImpl::new(env) }
}

// Kotlin line 39
pub struct RequiredSelectionSetGenImpl {
    env: ViaductGenEnv,
    parent_field_coordinates: HashSet<TypeOrFieldCoordinate>,
}

impl RequiredSelectionSetGenImpl {
    pub fn new(env: ViaductGenEnv) -> Self {
        Self { env, parent_field_coordinates: todo!("derive property at Kotlin line 80") }
    }

    pub fn gen_(&self, tfc: TypeOrFieldCoordinate, type_condition: String, for_checker: bool, depth: i32, variable_name_prefix: String) -> Option<RequiredSelectionSet> {
        let cw = self.env.cfg[RequiredSelectionSetWeight];
        if depth >= cw.max || !self.env.rs.sample_weight(cw.weight) { return None };
        let state = gen_document_state(tfc, type_condition, for_checker).unwrap_or_else(|| return None);
        let selections = state.to_parsed_selections(type_condition).with_variable_prefix(variable_name_prefix);
        let variables_resolvers = state.variables.variables.todo!("translate CallExpression at Kotlin line 53");
        let rss = RequiredSelectionSet::new(selections, variables_resolvers, for_checker);
        return rss;
    }

    fn with_variable_prefix(&self, prefix: String) -> ParsedSelections {
        if prefix.is_empty() { return self };
        let document = AstTransformer::new()::transform(to_document(), todo!("translate ObjectLiteralExpression at Kotlin line 70"));
        return ParsedSelections::from_document(type_name, todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 77"));
    }

    fn gen_document_state(&self, tfc: TypeOrFieldCoordinate, type_condition: String, for_checker: bool) -> Option<DocumentGenCtx> {
        let state = DocumentGenCtx::new(self.env.schemas, self.env.schemas.schema.get_type_as(type_condition));
        let blocked_coordinates = expand_blocked_coordinates(self.env.cfg[BanSelectionCoordinates] + self.env.coordinate_index.after(tfc) + tfc + (if for_checker { self.parent_field_coordinates } else { HashSet::new() }));
        let cfg = self.env.cfg + (todo!("translate BinaryExpression at Kotlin line 107")) + (todo!("translate BinaryExpression at Kotlin line 108"));
        if state.selectable_fields(cfg).is_empty() {
            return None;
        };
        let doc_gen_env = DocumentGenEnv::new(self.env.schemas, cfg, self.env.rs);
        doc_gen_env.selection_set_gen.gen_(state);
        return state;
    }

    fn expand_blocked_coordinates(&self, blocked: HashSet<TypeOrFieldCoordinate>) -> HashSet<TypeOrFieldCoordinate> { blocked + expand_blocked_field_coordinates(blocked) + expand_blocked_type_coordinates(blocked) }

    fn expand_blocked_field_coordinates(&self, blocked: HashSet<TypeOrFieldCoordinate>) -> HashSet<TypeOrFieldCoordinate> { blocked.todo!("translate CallExpression at Kotlin line 137").to_set() }

    fn expand_blocked_type_coordinates(&self, blocked: HashSet<TypeOrFieldCoordinate>) -> HashSet<TypeOrFieldCoordinate> {
        let blocked_object_types = blocked.todo!("translate CallExpression at Kotlin line 151").todo!("translate CallExpression at Kotlin line 152").to_set();
        if blocked_object_types.is_empty() { return HashSet::new() };
        return self.env.schemas.schema.type_map.values.filter_is_instance().todo!("translate CallExpression at Kotlin line 160").to_set();
    }

    fn to_parsed_selections(&self, type_condition: String) -> ParsedSelections {
        let fragment_defs = fragments.fragments.todo!("translate CallExpression at Kotlin line 175");
        let main_fragment = FragmentDefinition::new_fragment_definition()::name(EntryPointFragmentName)::type_condition(TypeName::new(type_condition))::selection_set(sb.build())::build();
        let all_fragments = (fragment_defs + main_fragment).todo!("translate CallExpression at Kotlin line 182");
        return ParsedSelections::new(type_condition, sb.build(), all_fragments);
    }
}
