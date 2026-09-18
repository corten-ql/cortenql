// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/requiredselections/KotlinRequiredSelectionsContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;

// Kotlin line 13
pub struct InitialStringQuery {

}

impl InitialStringQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 16
pub struct KotlinRequiredSelectionsContractTest {

}

impl KotlinRequiredSelectionsContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinRequiredSelectionsContractTest_Query_GlobalConfigResolver {

}

impl KotlinRequiredSelectionsContractTest_Query_GlobalConfigResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "B".to_owned() }
}

pub struct KotlinRequiredSelectionsContractTest_Query_BarResolver {

}

impl KotlinRequiredSelectionsContractTest_Query_BarResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Bar { Bar::Builder::new(ctx)::value("B".to_owned())::build() }
}

pub struct KotlinRequiredSelectionsContractTest_Query_BazResolver {

}

impl KotlinRequiredSelectionsContractTest_Query_BazResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Baz { Baz::Builder::new(ctx)::id(ctx.global_id_for(Baz::reflection, "baz1".to_owned()))::x(100)::build() }
}

pub struct KotlinRequiredSelectionsContractTest_Query_String1Resolver {

}

impl KotlinRequiredSelectionsContractTest_Query_String1Resolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let value = todo!("translate SafeQualifiedExpression at Kotlin line 35");
        return format!("A:{}", value);
    }
}

pub struct KotlinRequiredSelectionsContractTest_Query_InitialStringResolver {

}

impl KotlinRequiredSelectionsContractTest_Query_InitialStringResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { "InitialValue".to_owned() }
}

pub struct KotlinRequiredSelectionsContractTest_Mutation_String1Resolver {

}

impl KotlinRequiredSelectionsContractTest_Mutation_String1Resolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let current = ctx.query(InitialStringQuery).get_initial_string_or_throw();
        return format!("Mutated from: {}", current);
    }
}

pub struct KotlinRequiredSelectionsContractTest_Bar_ValueResolver {

}

impl KotlinRequiredSelectionsContractTest_Bar_ValueResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Option<String> { "B".to_owned() }
}

pub struct KotlinRequiredSelectionsContractTest_Baz_YResolver {

}

impl KotlinRequiredSelectionsContractTest_Baz_YResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let config = ctx.get_query_value().get_global_config_or_throw();
        let x = ctx.get_object_value().get_x_or_throw();
        return format!("{} item with value {}", config, x);
    }
}
