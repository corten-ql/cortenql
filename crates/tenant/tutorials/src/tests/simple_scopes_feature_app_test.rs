// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial06/SimpleScopesFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;
use vd_service_wiring::viaduct_builder::SchemaScopeInfo;
use vd_service_api::schema_id::SchemaId;

// Kotlin line 12
pub struct SimpleScopesFeatureAppTest {

}

impl SimpleScopesFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn customer_app_can_access_user_orders_but_not_admin_data(&self) {
        let customer_schema = SchemaScopeInfo::Scoped::new("CUSTOMER_API".to_owned(), set_of("USER".to_owned()));
        with_scoped_schemas(vec![customer_schema]);
        execute(todo!("translate StringTemplateExpression at Kotlin line 104").trim_indent(), customer_schema.schema_id).todo!("translate CallExpression at Kotlin line 110");
        execute(todo!("translate StringTemplateExpression at Kotlin line 118").trim_indent(), customer_schema.schema_id).todo!("translate CallExpression at Kotlin line 124");
    }

    pub fn admin_dashboard_can_access_admin_data_but_not_user_specific_data(&self) {
        let admin_schema = SchemaScopeInfo::Scoped::new("ADMIN_API".to_owned(), set_of("ADMIN".to_owned()));
        with_scoped_schemas(vec![admin_schema]);
        execute(todo!("translate StringTemplateExpression at Kotlin line 153").trim_indent(), admin_schema.schema_id).todo!("translate CallExpression at Kotlin line 159");
        execute(todo!("translate StringTemplateExpression at Kotlin line 167").trim_indent(), admin_schema.schema_id).todo!("translate CallExpression at Kotlin line 173");
    }

    pub fn internal_tools_with_both_scopes_can_access_everything(&self) {
        let internal_schema = SchemaScopeInfo::Scoped::new("INTERNAL_API".to_owned(), set_of("USER".to_owned(), "ADMIN".to_owned()));
        with_scoped_schemas(vec![internal_schema]);
        execute(todo!("translate StringTemplateExpression at Kotlin line 201").trim_indent(), internal_schema.schema_id).todo!("translate CallExpression at Kotlin line 208");
    }

    pub fn unknown_api_deployment_fails(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 220").trim_indent(), SchemaId::none).todo!("translate CallExpression at Kotlin line 226");
    }
}

pub struct SimpleScopesFeatureAppTest_MyOrdersResolver {

}

impl SimpleScopesFeatureAppTest_MyOrdersResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<String> {
        let user_id = ctx.arguments.user_id;
        let user_orders = todo!("translate WhenExpression at Kotlin line 69");
        return user_orders;
    }
}

pub struct SimpleScopesFeatureAppTest_AllUserDataResolver {

}

impl SimpleScopesFeatureAppTest_AllUserDataResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<String> {
        return vec!["User: john@example.com".to_owned(), "User: jane@example.com".to_owned()];
    }
}
