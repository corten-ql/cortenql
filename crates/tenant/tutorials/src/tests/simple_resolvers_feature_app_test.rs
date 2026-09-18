// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial03/SimpleResolversFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 13
pub trait SimpleResolversFeatureAppTest {
    fn query_returns_user_with_computed_full_name(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 148").trim_indent()).todo!("translate CallExpression at Kotlin line 157");
    }
    fn query_returns_different_user_data(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 171").trim_indent()).todo!("translate CallExpression at Kotlin line 180");
    }
    fn query_throws_error_for_unknown_user(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 195").trim_indent()).assert_has_error("User not found: unknown-user".to_owned());
    }
    fn resolver_returns_an_interface_type(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 208").trim_indent()).todo!("translate CallExpression at Kotlin line 216");
    }
    fn resolver_with_arguments_null_returns_an_object_type(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 229").trim_indent()).todo!("translate CallExpression at Kotlin line 238");
    }
}

pub struct SimpleResolversFeatureAppTest_UserNodeResolver {

}

impl SimpleResolversFeatureAppTest_UserNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let user_data = todo!("translate WhenExpression at Kotlin line 54");
        return User::todo!("translate CallExpression at Kotlin line 60");
    }
}

pub struct SimpleResolversFeatureAppTest_GetUserResolver {

}

impl SimpleResolversFeatureAppTest_GetUserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        return ctx.ref_(ctx.global_id_for(User::reflection, ctx.arguments.id));
    }
}

pub trait SimpleResolversFeatureAppTest_GetPersonResolver {
    async fn resolve(&self, ctx: Context) -> Person {
        return ctx.ref_(ctx.global_id_for(User::reflection, "john-doe".to_owned()));
    }
}

pub struct SimpleResolversFeatureAppTest_GetUserWithArgsResolver {

}

impl SimpleResolversFeatureAppTest_GetUserWithArgsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User {
        let firstname = ctx.arguments.firstname.unwrap_or_else(|| "DefaultFirst".to_owned());
        let lastname = ctx.arguments.lastname.unwrap_or_else(|| "DefaultLast".to_owned());
        let global_id = ctx.global_id_for(User::reflection, "args-user".to_owned());
        return User::Builder::new(ctx)::id(global_id)::firstname(firstname)::lastname(lastname)::build();
    }
}

pub struct SimpleResolversFeatureAppTest_User_FullNameResolver {

}

impl SimpleResolversFeatureAppTest_User_FullNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let firstname = ctx.get_object_value().get_firstname_or_throw();
        let lastname = ctx.get_object_value().get_lastname_or_throw();
        return format!("{} {}", firstname, lastname);
    }
}
