// Draft only. Source core/tenant/api/src/jmh/kotlin/viaduct/api/internal/ConvBuildBenchmark.kt
use std::collections::{HashMap, HashSet};
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::mocks::MockType;
use crate::type_::Type;
use crate::node_object::NodeObject;
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::tests::mocks::create_schema;
use vd_engine_api::selections_parser::SelectionsParser;

// Kotlin line 30
pub struct ConvBuildBenchmark {
    schema: EngineSchema,
    internal_ctx: InternalContext,
    root_type: GraphQLObjectType,
    interior_type: GraphQLObjectType,
    root_bounded_selection_set: EngineSelectionSet,
}

impl ConvBuildBenchmark {
    pub fn new() -> Self {
        Self { schema: todo!("derive property at Kotlin line 48"), internal_ctx: todo!("derive property at Kotlin line 49"), root_type: todo!("derive property at Kotlin line 50"), interior_type: todo!("derive property at Kotlin line 51"), root_bounded_selection_set: todo!("derive property at Kotlin line 52") }
    }

    pub fn setup(&self) {
        let sdl = todo!("translate PostfixExpression at Kotlin line 56").buffered_reader().todo!("translate CallExpression at Kotlin line 59");
        self.schema = create_schema(sdl);
        let lenient_reflection_loader = todo!("translate ObjectLiteralExpression at Kotlin line 62");
        self.internal_ctx = MockInternalContext::new(self.schema, lenient_reflection_loader);
        self.root_type = self.schema.schema.query_type;
        self.interior_type = todo!("translate PostfixExpression at Kotlin line 72");
        let scalar_field = self.root_type.field_definitions.todo!("translate CallExpression at Kotlin line 77");
        self.root_bounded_selection_set = create_engine_selection_set(SelectionsParser::parse(self.root_type.name, scalar_field.name), self.schema, HashMap::new());
        println!(todo!("translate StringTemplateExpression at Kotlin line 87") + todo!("translate StringTemplateExpression at Kotlin line 88") + todo!("translate StringTemplateExpression at Kotlin line 89"));
    }

    pub fn grt_conv_root_unbounded(&self, blackhole: Blackhole) {
        blackhole.consume(DefaultGRTConvFactory::create(self.internal_ctx, self.root_type, None, KeyMapping::field_name_to_field_name));
    }

    pub fn grt_conv_root_bounded(&self, blackhole: Blackhole) {
        blackhole.consume(DefaultGRTConvFactory::create(self.internal_ctx, self.root_type, self.root_bounded_selection_set, KeyMapping::selection_to_selection));
    }

    pub fn grt_conv_interior_unbounded(&self, blackhole: Blackhole) {
        blackhole.consume(DefaultGRTConvFactory::create(self.internal_ctx, self.interior_type, None, KeyMapping::field_name_to_field_name));
    }

    pub fn engine_value_conv_root_unbounded(&self, blackhole: Blackhole) {
        blackhole.consume(EngineValueConv::new(self.schema, self.root_type, None));
    }

    pub fn engine_value_conv_root_bounded(&self, blackhole: Blackhole) {
        blackhole.consume(EngineValueConv::new(self.schema, self.root_type, self.root_bounded_selection_set));
    }
}
