// Ported from SimpleBatchResolverFeatureAppTest.kt and BatchNodeResolverFeatureAppTest.kt
use std::sync::atomic::Ordering;
use std::sync::Arc;

use super::*;
use crate::batching::{module, Catalog, SCHEMA};

#[tokio::test]
async fn one_call_for_all_products() {
    let catalog = Arc::new(Catalog::default());
    let service = start(SCHEMA, module(catalog.clone()).unwrap()).await;
    let calls = || {
        let counters = [&catalog.product_calls, &catalog.price_calls, &catalog.stock_calls];
        counters.map(|calls| calls.swap(0, Ordering::Relaxed))
    };
    let expected = json!({ "products": [{ "name": "Product a" }, { "name": "Product bb" }, { "name": "Product a" }] });
    assert_eq!(expected, data(&service, r#"{ products(ids: ["a", "bb", "a"]) { name } }"#).await);
    assert_eq!([1, 0, 0], calls());
    let expected = json!({ "products": [{ "price": 1.0, "stock": 10 }, { "price": 2.0, "stock": 20 }] });
    assert_eq!(expected, data(&service, r#"{ products(ids: ["a", "bb"]) { price stock } }"#).await);
    assert_eq!([1, 1, 1], calls());
}

#[tokio::test]
async fn a_product_that_is_missing() {
    let service = start(SCHEMA, module(Arc::default()).unwrap()).await;
    let query = r#"{ products(ids: ["a", "x"]) { name } }"#;
    let (data, errors) = run_for(&service, &SchemaId::Base, query).await;
    assert_eq!(Value::Null, data, "the items of the list cannot be null");
    assert_eq!(1, errors.len());
    assert!(errors[0].contains("Product not found: x"), "{errors:?}");
}
