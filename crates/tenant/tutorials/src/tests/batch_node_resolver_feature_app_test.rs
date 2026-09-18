// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial08/BatchNodeResolverFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::field_value::FieldValue;
use vd_tenant_api::batching::batch_by_own_fields;
use vd_tenant_api::resolver::Resolver;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 18
pub struct BatchNodeResolverFeatureAppTest {

}

impl BatchNodeResolverFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn set_up(&self) {
        backend_batch_sizes.clear();
    }

    pub fn batch_node_resolver_efficiently_loads_multiple_products_with_single_database_call(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 163").trim_indent()).todo!("translate CallExpression at Kotlin line 173");
        kotlin_assert_equals(1, backend_batch_sizes.len(), "Expected exactly 1 backend batch".to_owned());
        kotlin_assert_equals(3, backend_batch_sizes.first(), "Expected batch size of 3 products".to_owned());
    }

    pub fn batch_resolver_works_with_single_product(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 207").trim_indent()).todo!("translate CallExpression at Kotlin line 216");
        kotlin_assert_equals(1, backend_batch_sizes.len(), "Expected exactly 1 backend batch".to_owned());
        kotlin_assert_equals(1, backend_batch_sizes.first(), "Expected batch size of 1 product".to_owned());
    }

    pub fn multiple_selection_shapes_are_grouped_by_own_fields(&self) {
        execute(todo!("translate StringTemplateExpression at Kotlin line 234").trim_indent()).todo!("translate CallExpression at Kotlin line 250");
        kotlin_assert_equals(2, backend_batch_sizes.len(), "Expected one backend batch per own-field set".to_owned());
        kotlin_assert_equals(vec![1, 3], backend_batch_sizes.sorted());
    }
}

pub struct BatchNodeResolverFeatureAppTest_Companion {
    pub backend_batch_sizes: Inferred,
}

impl BatchNodeResolverFeatureAppTest_Companion {
    pub fn new() -> Self {
        Self { backend_batch_sizes: ConcurrentLinkedQueue::new() }
    }
}

pub struct BatchNodeResolverFeatureAppTest_ProductNodeResolver {

}

impl BatchNodeResolverFeatureAppTest_ProductNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn batch_resolve(&self, contexts: Vec<Context>) -> HashMap<Context, FieldValue<Product>> { todo!("translate CallExpression at Kotlin line 88") }

    fn fetch_products_by_ids(&self, product_ids: Vec<String>) -> HashMap<String, ProductData> {
        let all_products = map_of(todo!("translate BinaryExpression at Kotlin line 122"), todo!("translate BinaryExpression at Kotlin line 123"), todo!("translate BinaryExpression at Kotlin line 124"), todo!("translate BinaryExpression at Kotlin line 125"), todo!("translate BinaryExpression at Kotlin line 126"));
        return all_products.todo!("translate CallExpression at Kotlin line 130");
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct BatchNodeResolverFeatureAppTest_ProductNodeResolver_ProductData {
    pub name: String,
    pub price: f64,
    pub category: String,
}

impl BatchNodeResolverFeatureAppTest_ProductNodeResolver_ProductData {
    pub fn new(name: String, price: f64, category: String) -> Self {
        Self { name, price, category }
    }
}

pub struct BatchNodeResolverFeatureAppTest_productsResolver {

}

impl BatchNodeResolverFeatureAppTest_productsResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Vec<Product> {
        return ctx.arguments.ids.todo!("translate CallExpression at Kotlin line 147");
    }
}

pub struct BatchNodeResolverFeatureAppTest_ProductResolver {

}

impl BatchNodeResolverFeatureAppTest_ProductResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Product {
        return ctx.ref_(ctx.global_id_for(Product::reflection, ctx.arguments.id));
    }
}
