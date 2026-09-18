// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/syncaccess/KotlinSyncObjectValueAccessContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;

// Kotlin line 14
pub struct KotlinSyncObjectValueAccessContractTest {

}

impl KotlinSyncObjectValueAccessContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinSyncObjectValueAccessContractTest_Query_WidgetResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Query_WidgetResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Widget { Widget::Builder::new(ctx)::id(ctx.global_id_for(Widget::reflection, "w1".to_owned()))::x(42)::build() }
}

pub struct KotlinSyncObjectValueAccessContractTest_Query_CompanyResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Query_CompanyResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Company { Company::Builder::new(ctx)::company_name("Airbnb".to_owned())::build() }
}

pub struct KotlinSyncObjectValueAccessContractTest_Query_OrganizationResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Query_OrganizationResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Organization { Organization::Builder::new(ctx)::name("Engineering".to_owned())::build() }
}

pub struct KotlinSyncObjectValueAccessContractTest_Query_ConfigResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Query_ConfigResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "SyncConfig".to_owned() }
}

pub struct KotlinSyncObjectValueAccessContractTest_Query_MultiplierResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Query_MultiplierResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { 10 }
}

pub struct KotlinSyncObjectValueAccessContractTest_Query_ContainerResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Query_ContainerResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Container { Container::Builder::new(ctx)::build() }
}

pub struct KotlinSyncObjectValueAccessContractTest_Widget_XLabelResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Widget_XLabelResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let x = ctx.get_object_value().get_x_or_throw();
        return format!("Sync access: x={}", x);
    }
}

pub struct KotlinSyncObjectValueAccessContractTest_Widget_ConfigLabelResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Widget_ConfigLabelResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let config = ctx.get_query_value().get_config_or_throw();
        return format!("Sync query access: config={}", config);
    }
}

pub struct KotlinSyncObjectValueAccessContractTest_Widget_CombinedResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Widget_CombinedResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let x = ctx.get_object_value().get_x_or_throw().unwrap_or_else(|| 0);
        let multiplier = ctx.get_query_value().get_multiplier_or_throw().unwrap_or_else(|| 1);
        return todo!("translate StringTemplateExpression at Kotlin line 69");
    }
}

pub struct KotlinSyncObjectValueAccessContractTest_Container_BarResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Container_BarResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Bar { Bar::Builder::new(ctx)::value("NestedValue".to_owned())::build() }
}

pub struct KotlinSyncObjectValueAccessContractTest_Container_LabelResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Container_LabelResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let bar_value = todo!("translate SafeQualifiedExpression at Kotlin line 81");
        return format!("Sync nested: bar.value={}", bar_value);
    }
}

pub struct KotlinSyncObjectValueAccessContractTest_Bar_ValueResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Bar_ValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<String> { "NestedValue".to_owned() }
}

pub struct KotlinSyncObjectValueAccessContractTest_Company_UserResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Company_UserResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> User { User::Builder::new(ctx)::build() }
}

pub struct KotlinSyncObjectValueAccessContractTest_Organization_CompanyResolver {

}

impl KotlinSyncObjectValueAccessContractTest_Organization_CompanyResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Company { Company::Builder::new(ctx)::company_name("Airbnb".to_owned())::build() }
}

pub struct KotlinSyncObjectValueAccessContractTest_User_ParentCompanyNameResolver {

}

impl KotlinSyncObjectValueAccessContractTest_User_ParentCompanyNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { todo!("translate PostfixExpression at Kotlin line 110").get_company_name_or_throw() }
}

pub struct KotlinSyncObjectValueAccessContractTest_User_ParentOrganizationNameResolver {

}

impl KotlinSyncObjectValueAccessContractTest_User_ParentOrganizationNameResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { todo!("translate PostfixExpression at Kotlin line 122").get_name_or_throw() }
}
