// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/ResolverSelectionProjector.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolver_metadata::ResolverType;
use crate::engine_selection_set_impl::EngineSelectionSetImpl;
use crate::engine_selection_set_impl::FieldSelection;
use crate::projected_engine_selection_set::ProjectedEngineSelectionSet;
use crate::engine_selection_set_impl::TypedFieldSelection;

// Kotlin line 19
pub struct ResolverSelectionProjector {
    schema: EngineSchema,
    dispatcher_registry: DispatcherRegistry,
    non_boundary_object_types: Inferred,
}

impl ResolverSelectionProjector {
    pub fn new(schema: EngineSchema, dispatcher_registry: DispatcherRegistry) -> Self {
        Self { schema, dispatcher_registry, non_boundary_object_types: ConcurrentHashMap::new() }
    }

    pub fn project(&self, selection_set: EngineSelectionSet, resolver_type: ResolverType) -> EngineSelectionSet { todo!("translate WhenExpression at Kotlin line 30") }

    fn project(&self, selection_set: EngineSelectionSetImpl, resolver_type: ResolverType, top_level: bool) -> EngineSelectionSetImpl { todo!("translate WhenExpression at Kotlin line 42") }

    fn project(&self, selection_set: EngineSelectionSetImpl, parent_type: GraphQLObjectType, resolver_type: ResolverType, top_level: bool) -> EngineSelectionSetImpl { selection_set.with_projected_selections(selection_set.typed_selections().todo!("translate CallExpression at Kotlin line 60")) }

    fn project_abstract(&self, selection_set: EngineSelectionSetImpl, resolver_type: ResolverType, top_level: bool) -> EngineSelectionSetImpl {
        let branches = non_boundary_object_types(selection_set.def, resolver_type, top_level).todo!("translate CallExpression at Kotlin line 71");
        let projected = selection_set.with_projected_selections(vec![]);
        return if branches.is_empty() { projected } else { projected + SelectionSet::new(branches) };
    }

    fn project(&self, selected: TypedFieldSelection, parent_type: GraphQLObjectType, resolver_type: ResolverType, top_level: bool) -> Option<FieldSelection> {
        if selected.field_name.starts_with("__".to_owned()) { return None };
        if is_boundary(todo!("translate BinaryExpression at Kotlin line 103")) { return None };
        if top_level && resolver_type == ResolverType::node && selected.field_name == "id".to_owned() {
            return None;
        };
        if !selected.has_subselections { return selected.selection };
        let output_type = selected.output_type(parent_type);
        if todo!("translate IsExpression at Kotlin line 114") && is_boundary(output_type.name) { return None };
        let projected_child = project(selected.child_selection_set(output_type), resolver_type, false);
        return if todo!("translate IsExpression at Kotlin line 121") && projected_child.is_empty() {
            None;
        } else {
            selected.selection.with_children(projected_child.valid_selection_set());
        };
    }

    fn non_boundary_object_types(&self, type_: GraphQLCompositeType, resolver_type: ResolverType, top_level: bool) -> Vec<GraphQLObjectType> {
        if top_level && resolver_type == ResolverType::node {
            return self.schema.rels.possible_object_types(type_).to_list();
        };
        return self.non_boundary_object_types.todo!("translate CallExpression at Kotlin line 136");
    }

    fn is_node_boundary(&self, type_: GraphQLObjectType, resolver_type: ResolverType, top_level: bool) -> bool { (!top_level || resolver_type != ResolverType::node) && is_boundary(type_.name) }

    fn is_boundary(&self, coordinate: Coordinate) -> bool { self.dispatcher_registry.get_field_resolver_dispatcher(coordinate.first, coordinate.second) != None }

    fn is_boundary(&self, type_name: String) -> bool { self.dispatcher_registry.get_node_resolver_dispatcher(type_name) != None }

    fn valid_selection_set(&self) -> SelectionSet { if selections.is_empty() {
        SelectionSet::new(vec![Field::new_field("__typename".to_owned())::build()]);
    } else { if todo!("translate IsExpression at Kotlin line 161") {
        SelectionSet::new(selections.todo!("translate CallExpression at Kotlin line 162"));
    } else {
        to_selection_set();
    } } }

    fn with_children(&self, children: SelectionSet) -> FieldSelection { copy(field.todo!("translate CallExpression at Kotlin line 167")) }

    fn as_impl(&self) -> EngineSelectionSetImpl { todo!("translate WhenExpression at Kotlin line 170") }
}

// Kotlin line 177
pub trait ResolverOwnedSelectionProjectable {
    fn project_owned_selections(&self, dispatcher_registry: DispatcherRegistry, resolver_type: ResolverType) -> EngineSelectionSet;
}
