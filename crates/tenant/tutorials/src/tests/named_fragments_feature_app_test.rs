// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial14/NamedFragmentsFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::fragment_from_annotation::FragmentFromAnnotation;
use vd_tenant_api::graph_ql_fragment::GraphQLFragment;
use vd_tenant_api::resolver::Resolver;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 15
pub struct NamedFragmentsFeatureAppTest {

}

impl NamedFragmentsFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn simple_named_fragment_provides_fields_to_the_resolver(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 138").trim_indent()).todo!("translate CallExpression at Kotlin line 145");
    }

    pub fn nested_named_fragment_composes_user_identity_with_email(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 157").trim_indent()).todo!("translate CallExpression at Kotlin line 164");
    }
}

pub struct NamedFragmentsFeatureAppTest_Companion {

}

impl NamedFragmentsFeatureAppTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct NamedFragmentsFeatureAppTest_Companion_UserIdentityFragment {

}

impl NamedFragmentsFeatureAppTest_Companion_UserIdentityFragment {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct NamedFragmentsFeatureAppTest_Companion_UserProfileFragment {

}

impl NamedFragmentsFeatureAppTest_Companion_UserProfileFragment {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct NamedFragmentsFeatureAppTest_Query_UserResolver {

}

impl NamedFragmentsFeatureAppTest_Query_UserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let id = ctx.arguments.id;
        return User::Builder::new(ctx)::id(id)::name(format!("User-{}", id))::email(format!("{}@example.com", id))::build();
    }
}

pub struct NamedFragmentsFeatureAppTest_User_CardResolver {

}

impl NamedFragmentsFeatureAppTest_User_CardResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let user = ctx.get_object_value();
        return todo!("translate StringTemplateExpression at Kotlin line 114");
    }
}

pub struct NamedFragmentsFeatureAppTest_User_ProfileResolver {

}

impl NamedFragmentsFeatureAppTest_User_ProfileResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let user = ctx.get_object_value();
        return todo!("translate StringTemplateExpression at Kotlin line 129");
    }
}
