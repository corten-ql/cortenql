// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/policycheck/PolicyCheckFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;
use vd_engine_api::checker_result::CheckerResult;
use vd_engine_api::checker_result_context::CheckerResultContext;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::required_selection_set::RequiredSelectionSet;
use vd_engine_api::checker_executor::CheckerExecutor;
use vd_engine_api::checker_executor_factory::CheckerExecutorFactory;

// Kotlin line 21
pub struct PolicyCheckFeatureAppTest {

}

impl PolicyCheckFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn setup_policy_check(&self) {
        todo!("translate CallExpression at Kotlin line 158");
    }

    pub fn field_returns_if_policy_check_passes(&self) {
        execute("query { canAccessField }".to_owned()).todo!("translate CallExpression at Kotlin line 167");
    }

    pub fn field_does_not_return_if_policy_check_fails(&self) {
        let result = execute("query { canNotAccessField }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 177")), result.to_specification()["data".to_owned()]);
        assert_eq!(1, result.errors.len());
        let error = result.errors[0];
        assert!(error.message.contains("This field is not accessible".to_owned()));
        assert_eq!(vec!["canNotAccessField".to_owned()], error.path);
    }

    pub fn type_returns_if_policy_check_passes_on_referenced_node(&self) {
        let internal_id = "person1".to_owned();
        let global_id = create_global_id_string(CanAccessPerson::reflection, internal_id);
        execute(format!("query { node(id: \"{}\") { ... on CanAccessPerson { id name ssn } } }", global_id)).todo!("translate CallExpression at Kotlin line 191");
    }

    pub fn throws_if_type_is_not_accessible_on_referenced_node(&self) {
        let internal_id = "person1".to_owned();
        let global_id = create_global_id_string(CanNotAccessPerson::reflection, internal_id);
        let result = execute(format!("query { node(id: \"{}\") { ... on CanNotAccessPerson { id name ssn } } }", global_id));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 210")), result.get_data());
        assert_eq!(1, result.errors.len());
        result.errors.first().todo!("translate CallExpression at Kotlin line 212");
    }

    pub fn type_should_return_null_if_policy_check_fails(&self) {
        let result = execute("query { canNotAccessType { name ssn } }".to_owned());
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 223")), result.get_data());
        assert_eq!(1, result.errors.len());
        result.errors.first().todo!("translate CallExpression at Kotlin line 225");
    }
}

pub struct PolicyCheckFeatureAppTest_Query_CanAccessFieldResolver {

}

impl PolicyCheckFeatureAppTest_Query_CanAccessFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        return "can see field".to_owned();
    }
}

pub struct PolicyCheckFeatureAppTest_Query_CanNotAccessFieldResolver {

}

impl PolicyCheckFeatureAppTest_Query_CanNotAccessFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "cannot see field".to_owned() }
}

pub struct PolicyCheckFeatureAppTest_Query_CanNotAccessTypeResolver {

}

impl PolicyCheckFeatureAppTest_Query_CanNotAccessTypeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> CanNotAccessPerson {
        return CanNotAccessPerson::Builder::new(ctx)::id(ctx.global_id_for(CanNotAccessPerson::reflection, "person2".to_owned()))::name("jane".to_owned())::ssn("social security number".to_owned())::build();
    }
}

pub struct PolicyCheckFeatureAppTest_CanAccessPersonNodeResolver {

}

impl PolicyCheckFeatureAppTest_CanAccessPersonNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> CanAccessPerson {
        return CanAccessPerson::Builder::new(ctx)::id(ctx.id)::name("john".to_owned())::ssn("social security number".to_owned())::build();
    }
}

pub struct PolicyCheckFeatureAppTest_CanNotAccessPersonNodeResolver {

}

impl PolicyCheckFeatureAppTest_CanNotAccessPersonNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> CanNotAccessPerson {
        return CanNotAccessPerson::Builder::new(ctx)::id(ctx.id)::name("jane".to_owned())::ssn("social security number".to_owned())::build();
    }
}

pub struct PolicyCheckFeatureAppTest_PolicyCheckExecutorFactory {
    schema: EngineSchema,
    graph_ql_schema: Inferred,
}

impl PolicyCheckFeatureAppTest_PolicyCheckExecutorFactory {
    pub fn new(schema: EngineSchema) -> Self {
        Self { schema, graph_ql_schema: schema.schema }
    }

    pub fn checker_executor_for_field(&self, schema: EngineSchema, type_name: String, field_name: String) -> Option<CheckerExecutor> {
        let graphql_field = todo!("translate SafeQualifiedExpression at Kotlin line 78").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 79"));
        if !graphql_field.has_applied_directive("policyCheck".to_owned()) {
            return None;
        };
        return get_checker_executor(graphql_field.get_applied_directive("policyCheck".to_owned()));
    }

    pub fn checker_executor_for_type(&self, schema: EngineSchema, type_name: String) -> Option<CheckerExecutor> {
        println!(format!("DEBUG: checkerExecutorForType called for type: {}", type_name));
        let graphql_type = self.graph_ql_schema.get_object_type(type_name).unwrap_or_else(|| todo!("map exception to Result at Kotlin line 96"));
        if !graphql_type.has_applied_directive("policyCheck".to_owned()) {
            println!(format!("DEBUG: No policyCheck directive found for type {}", type_name));
            return None;
        };
        println!(format!("DEBUG: Found policyCheck directive for type {}, returning executor", type_name));
        return get_checker_executor(graphql_type.get_applied_directive("policyCheck".to_owned()));
    }

    fn get_checker_executor(&self, policy_check_directive: GraphQLAppliedDirective) -> CheckerExecutor {
        let can_see = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 110");
        return PolicyCheckExecutor::new(can_see);
    }
}

pub struct PolicyCheckFeatureAppTest_PolicyCheckExecutor {
    can_see: Option<bool>,
    pub required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>,
}

impl PolicyCheckFeatureAppTest_PolicyCheckExecutor {
    pub fn new(can_see: Option<bool>, required_selection_sets: HashMap<String, Option<RequiredSelectionSet>>) -> Self {
        Self { can_see, required_selection_sets }
    }

    pub async fn execute(&self, arguments: HashMap<String, Option<KotlinAny>>, object_data_map: HashMap<String, Sync>, context: EngineExecutionContext, checker_type: CheckerType) -> CheckerResult {
        println!(format!("DEBUG: PolicyCheckExecutor.execute() called with canSee={}", self.can_see));
        todo!("translate TryExpression at Kotlin line 127");
        println!("DEBUG: PolicyCheckExecutor returning Success".to_owned());
        return CheckerResult::success;
    }

    fn test_execute(&self, can_access: Option<bool>) {
        todo!("translate WhenExpression at Kotlin line 138");
    }
}

pub struct PolicyCheckFeatureAppTest_PolicyCheckErrorResult {
    pub error: KotlinError,
}

impl PolicyCheckFeatureAppTest_PolicyCheckErrorResult {
    pub fn new(error: KotlinError) -> Self {
        Self { error }
    }

    pub fn is_error_for_resolver(&self, ctx: CheckerResultContext) -> bool { true }

    pub fn combine(&self, field_result: Error) -> Error { field_result }
}
