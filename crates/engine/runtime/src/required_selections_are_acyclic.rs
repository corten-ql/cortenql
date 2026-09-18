// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/tenantloading/RequiredSelectionsAreAcyclic.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use crate::required_selection_set_registry::RequiredSelectionSetRegistry;
use crate::engine_selection_set_factory_impl::EngineSelectionSetFactoryImpl;
use crate::validator::Validator;

// Kotlin line 13
pub trait RequiredSelectionsAreAcyclic {
    fn schema(&self) -> EngineSchema;
    fn engine_selection_set_factory(&self) -> Inferred { EngineSelectionSetFactoryImpl::new(self.schema) }
    fn validate(&self, ctx: RequiredSelectionsValidationCtx) {
        let registry = ctx.required_selection_set_registry;
        let graph = RequiredSelectionSetGraph::new();
        let visited = HashSet::new();
        if ctx.field_name != None {
            registry.get_field_resolver_required_selection_sets(ctx.type_name, ctx.field_name).todo!("translate CallExpression at Kotlin line 48");
            registry.get_field_checker_required_selection_sets(ctx.type_name, ctx.field_name).todo!("translate CallExpression at Kotlin line 51");
        } else {
            registry.get_type_checker_required_selection_sets(ctx.type_name).todo!("translate CallExpression at Kotlin line 55");
        };
        graph.assert_acyclic();
    }
    fn populate(&self, graph: RequiredSelectionSetGraph, registry: RequiredSelectionSetRegistry, rss: RequiredSelectionSet, coord: TypeOrFieldCoordinate, visited: HashSet<(RequiredSelectionSet, TypeOrFieldCoordinate)>) {
        if !visited.add(todo!("translate BinaryExpression at Kotlin line 71")) { return };
        let obj_coords = rss.object_coords(registry);
        if rss.for_checker {
            graph.add_checker_node(coord, obj_coords);
        } else {
            graph.add_resolver_node(coord, obj_coords);
        };
        todo!("translate ForExpression at Kotlin line 80");
    }
    fn object_coords(&self, registry: RequiredSelectionSetRegistry) -> HashSet<TypeOrFieldCoordinate> {
        let coords = self.engine_selection_set_factory.engine_selection_set(selections, HashMap::new()).object_coords().to_mutable_set();
        variables_resolvers.todo!("translate CallExpression at Kotlin line 103");
        return coords;
    }
    fn object_coords(&self) -> HashSet<TypeOrFieldCoordinate> { todo!("translate CallExpression at Kotlin line 114") }
    fn object_types(&self, type_name: String) -> Vec<String> {
        let type_ = self.schema.schema.get_type(type_name);
        return todo!("translate WhenExpression at Kotlin line 135");
    }
}
