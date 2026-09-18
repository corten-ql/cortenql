// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial09/VariablesDirectivesFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variable::Variable;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;

// Kotlin line 17
pub struct VariablesDirectivesFeatureAppTest {

}

impl VariablesDirectivesFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn pattern_1_declarative_variables_from_arguments_control_field_fetching(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 151")).todo!("translate CallExpression at Kotlin line 151");
        execute(todo!("translate StringTemplateExpression at Kotlin line 161")).todo!("translate CallExpression at Kotlin line 161");
    }

    pub fn pattern_2_variables_provider_computes_directive_values_at_runtime(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 214")).todo!("translate CallExpression at Kotlin line 214");
    }

    pub fn pattern_3_variables_provider_with_resolver_arguments_for_conditional_control(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 260")).todo!("translate CallExpression at Kotlin line 260");
        execute(todo!("translate StringTemplateExpression at Kotlin line 269")).todo!("translate CallExpression at Kotlin line 269");
    }
}

pub struct VariablesDirectivesFeatureAppTest_Companion {
    pub user1: Inferred,
    pub user2: Inferred,
    pub reviews_user_1_anonymous: Inferred,
    pub reviews_user_1_verified: Inferred,
    pub reviews_user_2_anonymous: Inferred,
    pub reviews_user_2_verified: Inferred,
}

impl VariablesDirectivesFeatureAppTest_Companion {
    pub fn new() -> Self {
        Self { user1: UserModel::new("user-123".to_owned(), "John Doe".to_owned()), user2: UserModel::new("user-456".to_owned(), "Jane Smith".to_owned()), reviews_user_1_anonymous: vec!["Bad!".to_owned(), "Won't buy again".to_owned()], reviews_user_1_verified: vec!["Great product!".to_owned(), "Loved the service".to_owned(), "Will buy again".to_owned()], reviews_user_2_anonymous: vec!["Bad Quality".to_owned(), "Fast delivery".to_owned()], reviews_user_2_verified: vec!["Defective Product".to_owned(), "Fast delivery".to_owned()] }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct VariablesDirectivesFeatureAppTest_Companion_UserModel {
    pub id: String,
    pub name: String,
}

impl VariablesDirectivesFeatureAppTest_Companion_UserModel {
    pub fn new(id: String, name: String) -> Self {
        Self { id, name }
    }
}

pub struct VariablesDirectivesFeatureAppTest_UserNodeResolver {

}

impl VariablesDirectivesFeatureAppTest_UserNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let user_data = todo!("translate WhenExpression at Kotlin line 73");
        return User::Builder::new(ctx)::id(ctx.id)::name(user_data)::build();
    }
}

pub struct VariablesDirectivesFeatureAppTest_QueryUserResolver {

}

impl VariablesDirectivesFeatureAppTest_QueryUserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        return ctx.ref_(ctx.global_id_for(User::reflection, ctx.arguments.id));
    }
}

pub struct VariablesDirectivesFeatureAppTest_UserAnonymousReviews {

}

impl VariablesDirectivesFeatureAppTest_UserAnonymousReviews {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<String> {
        return todo!("translate WhenExpression at Kotlin line 96");
    }
}

pub struct VariablesDirectivesFeatureAppTest_UserVerifiedReviews {

}

impl VariablesDirectivesFeatureAppTest_UserVerifiedReviews {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<String> {
        return todo!("translate WhenExpression at Kotlin line 107");
    }
}

pub struct VariablesDirectivesFeatureAppTest_UserReviewsResolver {

}

impl VariablesDirectivesFeatureAppTest_UserReviewsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<String> {
        return if ctx.arguments.anonymous {
            ctx.get_object_value().get_anonymous_reviews_or_throw() + ctx.get_object_value().get_verified_reviews_or_throw();
        } else {
            ctx.get_object_value().get_verified_reviews_or_throw();
        };
    }
}

pub struct VariablesDirectivesFeatureAppTest_UserComputedReviews {

}

impl VariablesDirectivesFeatureAppTest_UserComputedReviews {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<String> {
        return todo!("translate TryExpression at Kotlin line 194");
    }
}

pub struct VariablesDirectivesFeatureAppTest_UserComputedReviews_Vars {

}

impl VariablesDirectivesFeatureAppTest_UserComputedReviews_Vars {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<NoArguments>) -> HashMap<String, KotlinAny> {
        return map_of(todo!("translate BinaryExpression at Kotlin line 207"));
    }
}

pub struct VariablesDirectivesFeatureAppTest_UserComputedReviewsWithArgs {

}

impl VariablesDirectivesFeatureAppTest_UserComputedReviewsWithArgs {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<String> {
        return todo!("translate TryExpression at Kotlin line 239");
    }
}

pub struct VariablesDirectivesFeatureAppTest_UserComputedReviewsWithArgs_Vars {

}

impl VariablesDirectivesFeatureAppTest_UserComputedReviewsWithArgs_Vars {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<User_ComputedReviewsWithArgs_Arguments>) -> HashMap<String, KotlinAny> {
        let should_skip_anonymous = todo!("translate WhenExpression at Kotlin line 249");
        return map_of(todo!("translate BinaryExpression at Kotlin line 253"));
    }
}
