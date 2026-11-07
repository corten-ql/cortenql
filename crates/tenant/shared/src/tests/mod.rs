mod connection_arguments_support_test;
mod input_test;
mod node_batch_test;
mod offset_cursor_codec_test;
mod overlay_engine_object_data_test;

use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_graphql::graph_ql_schema::GraphQLSchema;

fn schema(sdl: &str) -> EngineSchema {
    EngineSchema::new(GraphQLSchema::parse(sdl, "test.graphqls").unwrap())
}
