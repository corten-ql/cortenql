// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/RoundTripTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::configs::SchemaSize;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 17
pub struct RoundTripTest {

}

impl RoundTripTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn round_trip_with_5000_type_arb_schema(&self) {
        let cfg = Config::default + (todo!("translate BinaryExpression at Kotlin line 36"));
        let rs = RandomSource::seeded(42i64);
        let graph_ql_schema = Arb::graph_ql_schema(cfg)::next(rs);
        let schema_sdl = graphql.schema.idl.SchemaPrinter::new().print(graph_ql_schema);
        let temp_file = File::create_temp_file("arb-schema".to_owned(), ".graphqls".to_owned());
        todo!("translate TryExpression at Kotlin line 45");
    }

    pub fn round_trip_with_large_schema_4(&self) {
        let resource_path = "large-schema-4/large-schema-4.graphqls.zip".to_owned();
        let zip_resource = Resources::get_resource(resource_path);
        let temp_file = File::create_temp_file("large-schema-4".to_owned(), ".graphqls".to_owned());
        todo!("translate TryExpression at Kotlin line 70");
    }

    pub fn round_trip_with_large_schema_5(&self) {
        let resource_path = "large-schema-5/large-schema-5.graphqls.zip".to_owned();
        let zip_resource = Resources::get_resource(resource_path);
        let temp_file = File::create_temp_file("large-schema-5".to_owned(), ".graphqls".to_owned());
        todo!("translate TryExpression at Kotlin line 103");
    }
}
