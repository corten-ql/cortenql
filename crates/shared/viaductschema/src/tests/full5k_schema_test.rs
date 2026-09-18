// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/graphqljava/Full5kSchemaTest.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use crate::invariants::check_viaduct_schema_invariants;
use crate::tests::schema_diff::SchemaDiff;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 17
pub struct Full5kSchemaTest {

}

impl Full5kSchemaTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn run_gj_schema_check_on_5k_schema(&self) {
        GJSchemaCheck::new(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 65"), gj_schema)::assert_empty("\n".to_owned());
    }

    pub fn run_schema_invariant_checks_on_gj_schema_raw(&self) {
        FailureCollector::new()::todo!("translate CallExpression at Kotlin line 70")::assert_empty("\n".to_owned());
    }

    pub fn sanity_check_of_schema_differencer(&self) {
        SchemaDiff::new(schema, schema, true)::diff()::assert_empty("\n".to_owned());
    }

    pub fn compare_gj_schema_raw_to_gj_schema(&self) {
        SchemaDiff::new(schema, schemaraw)::diff()::assert_empty("\n".to_owned());
    }

    pub fn noop_filter_preserves_5k_schema_identity(&self) {
        let class_loader = todo!("translate ClassLiteralExpression at Kotlin line 87").java.class_loader;
        let schema_src = class_loader.get_resource_as_stream("arb-schema-5k/arb-schema-5k.graphqls".to_owned()).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 89"));
        let reg = SchemaParser::new()::parse(schema_src);
        let arb_schema = ViaductSchema::from_type_definition_registry(reg);
        let noop_filtered_arb_schema = arb_schema.filter(NoopSchemaFilter::new());
        SchemaDiff::new(arb_schema, noop_filtered_arb_schema)::diff()::assert_empty("\n".to_owned());
    }
}

pub struct Full5kSchemaTest_Companion {
    pub gj_schema: GraphQLSchema,
    pub schema: ViaductSchema,
    pub schemaraw: ViaductSchema,
}

impl Full5kSchemaTest_Companion {
    pub fn new() -> Self {
        Self { gj_schema: todo!("derive property at Kotlin line 29"), schema: todo!("derive property at Kotlin line 30"), schemaraw: todo!("derive property at Kotlin line 31") }
    }

    pub fn load_schema(&self) {
        let class_loader = todo!("translate ClassLiteralExpression at Kotlin line 36").java.class_loader;
        let schema_src = class_loader.get_resource_as_stream("arb-schema-5k/arb-schema-5k.graphqls".to_owned()).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 38"));
        let reg = SchemaParser::new()::parse(schema_src);
        self.gj_schema = UnExecutableSchemaGenerator::make_un_executable_schema(reg);
        self.schema = ViaductSchema::from_graph_ql_schema(self.gj_schema);
        let builtin_directives = vec!["include".to_owned(), "skip".to_owned(), "defer".to_owned(), "experimental_disableErrorPropagation".to_owned()];
        let missing_directives = builtin_directives.todo!("translate CallExpression at Kotlin line 46");
        if missing_directives.is_not_empty() {
            let directives_def = todo!("translate CallExpression at Kotlin line 48");
            if directives_def.is_not_blank() {
                reg.merge(SchemaParser::new()::parse(directives_def));
            };
        };
        self.schemaraw = ViaductSchema::from_type_definition_registry(reg);
        Assertions::assert_not_null(self.schema);
    }
}
