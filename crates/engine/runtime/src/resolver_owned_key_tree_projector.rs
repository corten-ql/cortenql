// Draft only. Source core/engine/runtime/src/main/kotlin/viaduct/engine/runtime/execution/ResolverOwnedKeyTreeProjector.kt
use std::collections::{HashMap, HashSet};
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::resolver_metadata::ResolverType;
use crate::dispatcher_registry::DispatcherRegistry;
use crate::key_tree::KeyTree;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 13
pub fn project_resolver_owned_selections(receiver: QueryPlan, schema: EngineSchema, context: QueryPlanFilterCtx, source: SelectionSet, projection_type: Option<GraphQLObjectType>, dispatcher_registry: DispatcherRegistry, resolver_type: ResolverType) -> QueryPlan {
    let owned_shape = key_tree(schema, context, source, projection_type).resolver_owned_shape(schema, dispatcher_registry, resolver_type);
    return filter_to(owned_shape, context, source, projection_type);
}

// Kotlin line 40
pub fn resolver_owned_shape(receiver: KeyTree, schema: EngineSchema, dispatcher_registry: DispatcherRegistry, resolver_type: ResolverType) -> KeyTree { ResolverOwnedKeyTreeProjector::new(schema, dispatcher_registry, resolver_type)::project(self, true) }

// Kotlin line 57
pub struct ResolverOwnedKeyTreeProjector {
    schema: EngineSchema,
    dispatcher_registry: DispatcherRegistry,
    resolver_type: ResolverType,
}

impl ResolverOwnedKeyTreeProjector {
    pub fn new(schema: EngineSchema, dispatcher_registry: DispatcherRegistry, resolver_type: ResolverType) -> Self {
        Self { schema, dispatcher_registry, resolver_type }
    }

    pub fn project(&self, tree: KeyTree, top_level: bool) -> KeyTree {
        let projected_by_type = linked_map_of();
        todo!("translate ForExpression at Kotlin line 67");
        return KeyTree::new(projected_by_type);
    }

    fn project_fields(&self, type_: GraphQLObjectType, fields: HashMap<Key, KeyTree>, top_level: bool) -> Option<HashMap<Key, KeyTree>> {
        if is_type_boundary(type_, top_level) { return None };
        let projected_fields = linked_map_of();
        todo!("translate ForExpression at Kotlin line 83");
        return projected_fields.todo!("translate CallExpression at Kotlin line 88");
    }

    fn project_field(&self, parent_type: GraphQLObjectType, key: Key, children: KeyTree, top_level: bool) -> Option<KeyTree> {
        if is_omitted_field(parent_type, key, top_level) { return None };
        let output_type = todo!("translate SafeQualifiedExpression at Kotlin line 99");
        if is_output_boundary(output_type, children) { return None };
        return if todo!("translate IsExpression at Kotlin line 104") {
            project_composite(children, output_type);
        } else {
            children;
        };
    }

    fn is_omitted_field(&self, parent_type: GraphQLObjectType, key: Key, top_level: bool) -> bool { key.name.starts_with("__".to_owned()) || is_top_level_node_id(key, top_level) || self.dispatcher_registry.get_field_resolver_dispatcher(parent_type.name, key.name) != None }

    fn is_top_level_node_id(&self, key: Key, top_level: bool) -> bool { top_level && self.resolver_type == ResolverType::node && key.name == "id".to_owned() }

    fn is_output_boundary(&self, output_type: Option<GraphQLType>, children: KeyTree) -> bool { todo!("translate WhenExpression at Kotlin line 132") }

    fn candidate_types(&self, output_type: GraphQLCompositeType, children: KeyTree) -> Vec<GraphQLObjectType> {
        let selected_types = children.keys_by_type().keys;
        return if selected_types.is_empty() {
            self.schema.rels.possible_object_types(output_type);
        } else {
            selected_types;
        };
    }

    fn project_composite(&self, children: KeyTree, output_type: GraphQLCompositeType) -> KeyTree { project(children, false).todo!("translate CallExpression at Kotlin line 155").unwrap_or_else(|| valid_empty_shape(output_type)) }

    fn valid_empty_shape(&self, type_: GraphQLCompositeType) -> KeyTree { KeyTree::new(self.schema.rels.possible_object_types(type_).filter_not(todo!("translate CallableReferenceExpression at Kotlin line 161")).todo!("translate CallExpression at Kotlin line 162")) }

    fn is_type_boundary(&self, type_: GraphQLObjectType, top_level: bool) -> bool { is_node_boundary(type_) && (!top_level || self.resolver_type != ResolverType::node) }

    fn is_node_boundary(&self, type_: GraphQLObjectType) -> bool { self.dispatcher_registry.get_node_resolver_dispatcher(type_.name) != None }
}
