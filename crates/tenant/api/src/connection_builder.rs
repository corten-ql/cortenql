// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/ConnectionBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::connection_field_execution_context::ConnectionFieldExecutionContext;
use crate::execution_context::ExecutionContext;
use crate::type_::Type;
use crate::backward_connection_arguments::BackwardConnectionArguments;
use crate::connection::Connection;
use crate::connection_arguments::ConnectionArguments;
use crate::edge::Edge;
use crate::forward_connection_arguments::ForwardConnectionArguments;
use crate::offset_cursor::OffsetCursor;
use crate::offset_limit::OffsetLimit;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_apiannotations::stable_api::StableApi;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_object_data_builder::EngineObjectDataBuilder;
use vd_shared_errors::exceptions::handle_framework_errors;

// Kotlin line 21
pub struct ConnectionBuilder<C, E, N> {
    pub execution_context: ExecutionContext,
    pub graph_ql_object_type: GraphQLObjectType,
    pub base_engine_object_data: Option<Sync>,
    edge_type: Type<E>,
    pub connection_context: ConnectionFieldExecutionContext<KotlinAny, KotlinAny, KotlinAny, C>,
    pub arguments: ConnectionArguments,
}

impl<C, E, N> ConnectionBuilder<C, E, N> {
    pub fn new(execution_context: ExecutionContext, graph_ql_object_type: GraphQLObjectType, base_engine_object_data: Option<Sync>, edge_type: Type<E>) -> Self {
        Self { execution_context, graph_ql_object_type, base_engine_object_data, edge_type, connection_context: todo!("derive property at Kotlin line 73"), arguments: todo!("derive property at Kotlin line 86") }
    }

    pub fn from_edges(&self, edges: Vec<E>, has_next_page: bool, has_previous_page: bool) -> ConnectionBuilder<C, E, N> { todo!("translate CallExpression at Kotlin line 129") }

    fn extract_cursor(&self, edge: E) -> String {
        let eod = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 138");
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 139").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 140"));
    }

    pub fn from_slice<I>(&self, items: Vec<I>, has_next_page: bool, build_node: Box<dyn Fn(I) -> Option<N>>) -> ConnectionBuilder<C, E, N> {
        todo!("translate CallExpression at Kotlin line 182");
        todo!("translate DestructuringDeclaration at Kotlin line 188");
        return build_edges(items, has_next_page, offset, limit, build_node);
    }

    pub fn from_slice<I>(&self, items: Vec<I>, offset_limit: OffsetLimit, has_next_page: bool, build_node: Box<dyn Fn(I) -> Option<N>>) -> ConnectionBuilder<C, E, N> {
        todo!("translate CallExpression at Kotlin line 228");
        return build_edges(items, has_next_page, offset_limit.offset, offset_limit.limit, build_node);
    }

    pub fn from_list<I>(&self, items: Vec<I>, build_node: Box<dyn Fn(I) -> Option<N>>) -> ConnectionBuilder<C, E, N> { from_list(items, 20, build_node) }

    pub fn from_list<I>(&self, items: Vec<I>, default_page_size: i32, build_node: Box<dyn Fn(I) -> Option<N>>) -> ConnectionBuilder<C, E, N> {
        todo!("translate CallExpression at Kotlin line 270");
        let offset_limit = self.arguments.to_offset_limit(default_page_size);
        let offset = if offset_limit.offset < 0 { max_of(0, items.len() + offset_limit.offset) } else { offset_limit.offset };
        let slice = items.drop(offset).take(offset_limit.limit);
        let has_next_page = offset.to_long() + offset_limit.limit.to_long() < items.len();
        return build_edges(slice, has_next_page, offset, offset_limit.limit, build_node);
    }

    fn build_edges<I>(&self, items: Vec<I>, has_next_page: bool, offset: i32, limit: i32, build_node: Box<dyn Fn(I) -> Option<N>>) -> ConnectionBuilder<C, E, N> {
        let edges = items.take(limit).todo!("translate CallExpression at Kotlin line 285");
        return from_edges(edges, has_next_page, offset > 0);
    }

    fn create_page_info(&self, has_next_page: bool, has_previous_page: bool, start_cursor: Option<String>, end_cursor: Option<String>) -> Sync {
        let page_info_type = self.execution_context.internal.schema.schema.get_object_type("PageInfo".to_owned()).unwrap_or_else(|| error("PageInfo type not found in schema".to_owned()));
        return EngineObjectDataBuilder::from(page_info_type)::put("hasNextPage".to_owned(), has_next_page)::put("hasPreviousPage".to_owned(), has_previous_page)::put("startCursor".to_owned(), start_cursor)::put("endCursor".to_owned(), end_cursor)::build();
    }
}
