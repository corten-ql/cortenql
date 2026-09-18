// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/mapping/KotlinMappingContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver_execution_context_extensions::ref_;
use vd_tenant_api::grt_domain::GRTDomain;
use vd_tenant_api::json_domain::JsonDomain;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 15
pub struct KotlinMappingContractTest {

}

impl KotlinMappingContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinMappingContractTest_UserNodeResolver {

}

impl KotlinMappingContractTest_UserNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User { User::Builder::new(ctx)::id(ctx.global_id_for(User::reflection, "1".to_owned()))::name("Frodo Baggins".to_owned())::dob(LocalDate::of(1954, Month::september, 22))::build() }
}

pub struct KotlinMappingContractTest_UserBirthYearResolver {

}

impl KotlinMappingContractTest_UserBirthYearResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get_dob_or_throw().year }
}

pub struct KotlinMappingContractTest_QueryUserResolver {

}

impl KotlinMappingContractTest_QueryUserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User { ctx.ref_("1".to_owned()) }
}

pub struct KotlinMappingContractTest_QuerySyncGrtToJsonResolver {

}

impl KotlinMappingContractTest_QuerySyncGrtToJsonResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let mapper = GRTDomain::new(ctx)::mapper_to(JsonDomain::new(ctx));
        let user = User::Builder::new(ctx)::id(ctx.global_id_for(User::reflection, "1".to_owned()))::name("Frodo Baggins".to_owned())::dob(LocalDate::of(1954, Month::september, 22))::birth_year(1954)::build();
        return mapper(user);
    }
}

pub struct KotlinMappingContractTest_QueryInputJsonToGrtResolver {

}

impl KotlinMappingContractTest_QueryInputJsonToGrtResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let mapper = JsonDomain::for_type(ctx, User::reflection)::mapper_to(GRTDomain::new(ctx));
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 54");
    }
}
