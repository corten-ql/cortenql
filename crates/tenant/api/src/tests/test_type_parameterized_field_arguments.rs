// Draft only. Source core/tenant/api/src/testFixtures/kotlin/viaduct/api/bootstrap/test/grts/TestType_ParameterizedField_Arguments.kt
use std::collections::{HashMap, HashSet};
use crate::input_like_base::InputLikeBase;
use crate::internal_context::InternalContext;
use crate::arguments::Arguments;
use vd_shared_apiannotations::internal_api::InternalApi;

// Kotlin line 9
pub struct TestType_ParameterizedField_Arguments {
    pub context: InternalContext,
    pub input_data: HashMap<String, Option<KotlinAny>>,
    pub graph_ql_input_object_type: GraphQLInputObjectType,
    pub experiment: Option<bool>,
}

impl TestType_ParameterizedField_Arguments {
    pub fn new(context: InternalContext, input_data: HashMap<String, Option<KotlinAny>>, graph_ql_input_object_type: GraphQLInputObjectType) -> Self {
        Self { context, input_data, graph_ql_input_object_type, experiment: todo!("derive property at Kotlin line 16") }
    }
}
