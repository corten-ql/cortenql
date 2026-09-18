// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/namedfragments/KotlinNamedFragmentsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::fragment_from_annotation::FragmentFromAnnotation;
use vd_tenant_api::graph_ql_fragment::GraphQLFragment;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 14
pub struct UserCoreFieldsFragment {

}

impl UserCoreFieldsFragment {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 17
pub struct ViewerNameFieldsFragment {

}

impl ViewerNameFieldsFragment {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 20
pub struct KotlinNamedFragmentsContractTest {

}

impl KotlinNamedFragmentsContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinNamedFragmentsContractTest_Query_UserResolver {

}

impl KotlinNamedFragmentsContractTest_Query_UserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let id = ctx.arguments.id;
        return User::Builder::new(ctx)::id(id)::name(format!("User-{}", id))::build();
    }
}

pub struct KotlinNamedFragmentsContractTest_Query_ViewerResolver {

}

impl KotlinNamedFragmentsContractTest_Query_ViewerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        return User::Builder::new(ctx)::id("viewer-42".to_owned())::name("ViewerUser".to_owned())::build();
    }
}

pub struct KotlinNamedFragmentsContractTest_User_LabelResolver {

}

impl KotlinNamedFragmentsContractTest_User_LabelResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let id = ctx.get_object_value().get_id_or_throw();
        let name = ctx.get_object_value().get_name_or_throw();
        return format!("{}:{}", id, name);
    }
}

pub struct KotlinNamedFragmentsContractTest_User_GreetingResolver {

}

impl KotlinNamedFragmentsContractTest_User_GreetingResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let viewer_name = todo!("translate SafeQualifiedExpression at Kotlin line 50");
        return format!("{}-greeting", viewer_name);
    }
}
