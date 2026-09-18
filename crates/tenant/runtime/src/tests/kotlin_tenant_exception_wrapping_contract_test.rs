// Draft only. Source core/tenant/runtime/src/test/kotlin/viaduct/tenant/runtime/execution/batchresolver/tenantexceptionpassthrough/KotlinTenantExceptionWrappingContractTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::graph_ql_operation::GraphQLOperation;
use vd_tenant_api::query_from_annotation::QueryFromAnnotation;
use vd_tenant_api::resolver::Resolver;
use vd_shared_errors::exceptions::ErroneousFieldException;
use vd_shared_errors::exceptions::FieldError;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_service_api::global_id_codec_default::GlobalIDCodecDefault;

// Kotlin line 22
pub struct NodeDependencyQuery {

}

impl NodeDependencyQuery {
    pub fn new() -> Self {
        Self {  }
    }
}

// Kotlin line 25
pub struct KotlinTenantExceptionWrappingContractTest {

}

impl KotlinTenantExceptionWrappingContractTest {
    pub fn new() -> Self {
        Self {  }
    }

// REVIEW excluded engine selector:     pub fn node_batch_error_entries_preserve_dependency_failures_and_healthy_siblings(&self, engine2: bool) {
        todo!("translate CallExpression at Kotlin line 29");
        let first = GlobalIDCodecDefault::serialize("DependentItem".to_owned(), "first".to_owned());
        let second = GlobalIDCodecDefault::serialize("DependentItem".to_owned(), "second".to_owned());
        let result = execute(todo!("translate StringTemplateExpression at Kotlin line 37"));
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 39"), todo!("translate BinaryExpression at Kotlin line 39")), result.get_data());
        assert_eq!(1, result.errors.len());
        let error = result.errors.single();
        assert_eq!(vec!["second".to_owned()], error.path);
        assert!(error.message.contains("node dependency failed".to_owned()));
        assert_false(error.message.contains("EngineErrorDataReadException".to_owned()));
        assert_false(error.extensions["isFrameworkError".to_owned()].to_string() == "true".to_owned());
    }

    pub fn set_node_batch_should_return_tenant_exception(&self, enabled: bool) {
        ItemResolver::should_return_tenant_exception = enabled;
    }

    pub fn set_node_batch_should_return_erroneous_field_exception(&self, enabled: bool) {
        ItemResolver::should_return_erroneous_field_exception = enabled;
    }
}

pub struct KotlinTenantExceptionWrappingContractTest_Query_DependentItemResolver {

}

impl KotlinTenantExceptionWrappingContractTest_Query_DependentItemResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> DependentItem { ctx.ref_(ctx.arguments.id) }
}

pub struct KotlinTenantExceptionWrappingContractTest_Query_DependencyResolver {

}

impl KotlinTenantExceptionWrappingContractTest_Query_DependencyResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> String { error("node dependency failed".to_owned()) }
}

pub struct KotlinTenantExceptionWrappingContractTest_DependentItemResolver {

}

impl KotlinTenantExceptionWrappingContractTest_DependentItemResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> HashMap<Context, FieldValue<DependentItem>> { contexts.todo!("translate CallExpression at Kotlin line 61") }
}

pub struct KotlinTenantExceptionWrappingContractTest_Query_ItemResolver {

}

impl KotlinTenantExceptionWrappingContractTest_Query_ItemResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Item { ctx.ref_(ctx.arguments.id) }
}

pub struct KotlinTenantExceptionWrappingContractTest_ItemResolver {

}

impl KotlinTenantExceptionWrappingContractTest_ItemResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> HashMap<Context, FieldValue<Item>> { contexts.todo!("translate CallExpression at Kotlin line 92") }
}

pub struct KotlinTenantExceptionWrappingContractTest_ItemResolver_Companion {
    pub should_return_tenant_exception: bool,
    pub should_return_erroneous_field_exception: bool,
}

impl KotlinTenantExceptionWrappingContractTest_ItemResolver_Companion {
    pub fn new() -> Self {
        Self { should_return_tenant_exception: false, should_return_erroneous_field_exception: false }
    }
}
