// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/variablesprovider/KotlinVariablesProviderContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::variables_provider_context::VariablesProviderContext;
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::variable::Variable;
use vd_tenant_api::variables::Variables;
use vd_tenant_api::variables_provider::VariablesProvider;
use vd_tenant_api::arguments::Arguments;

// Kotlin line 13
pub struct KotlinVariablesProviderContractTest {

}

impl KotlinVariablesProviderContractTest {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct KotlinVariablesProviderContractTest_Query_FromArgumentFieldResolver {

}

impl KotlinVariablesProviderContractTest_Query_FromArgumentFieldResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get("intermediary".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 23")) }
}

pub struct KotlinVariablesProviderContractTest_Query_IntermediaryResolver {

}

impl KotlinVariablesProviderContractTest_Query_IntermediaryResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.arg }
}

pub struct KotlinVariablesProviderContractTest_Query_IntermediaryTakesInputResolver {

}

impl KotlinVariablesProviderContractTest_Query_IntermediaryTakesInputResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.arguments.input.x }
}

pub struct KotlinVariablesProviderContractTest_Query_IntermediaryTakesGlobalIDResolver {

}

impl KotlinVariablesProviderContractTest_Query_IntermediaryTakesGlobalIDResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { ctx.arguments.input }
}

pub struct KotlinVariablesProviderContractTest_Query_IntermediaryTakesNestedComplexInputResolver {

}

impl KotlinVariablesProviderContractTest_Query_IntermediaryTakesNestedComplexInputResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String {
        let input = ctx.arguments.input;
        return todo!("translate StringTemplateExpression at Kotlin line 45");
    }
}

pub struct KotlinVariablesProviderContractTest_Query_FromVariablesProviderResolver {

}

impl KotlinVariablesProviderContractTest_Query_FromVariablesProviderResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get("intermediary".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 57")) }
}

pub struct KotlinVariablesProviderContractTest_Query_FromVariablesProviderResolver_TestVariablesProvider {

}

impl KotlinVariablesProviderContractTest_Query_FromVariablesProviderResolver_TestVariablesProvider {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> { map_of(todo!("translate BinaryExpression at Kotlin line 61")) }
}

pub struct KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithInputResolver {

}

impl KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithInputResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> i32 { ctx.get_object_value().get("intermediaryTakesInput".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 73")) }
}

pub struct KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithInputResolver_TestVariablesProvider {

}

impl KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithInputResolver_TestVariablesProvider {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> {
        return map_of(todo!("translate BinaryExpression at Kotlin line 78"));
    }
}

pub struct KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithGlobalIDResolver {

}

impl KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithGlobalIDResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { ctx.get_object_value().get("intermediaryTakesGlobalID".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 91")) }
}

pub struct KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithGlobalIDResolver_TestVariablesProvider {

}

impl KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithGlobalIDResolver_TestVariablesProvider {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> {
        return map_of(todo!("translate BinaryExpression at Kotlin line 96"));
    }
}

pub struct KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithNestedComplexInputResolver {

}

impl KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithNestedComplexInputResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { ctx.get_object_value().get("intermediaryTakesNestedComplexInput".to_owned(), todo!("translate ClassLiteralExpression at Kotlin line 109")) }
}

pub struct KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithNestedComplexInputResolver_TestVariablesProvider {

}

impl KotlinVariablesProviderContractTest_Query_FromVariablesProviderWithNestedComplexInputResolver_TestVariablesProvider {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn provide(&self, context: VariablesProviderContext<Arguments>) -> HashMap<String, Option<KotlinAny>> {
        let complex_input = ComplexInput::Builder::new(context)::color(Color::red)::int_array(vec![1, 2, 3])::build();
        return map_of(todo!("translate BinaryExpression at Kotlin line 118"));
    }
}
