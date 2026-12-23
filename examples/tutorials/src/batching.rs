//! Resolvers that get several objects or nodes at once, to fetch them with one call.
use cortenql::prelude::*;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use cortenql::batching::selections;
use schema::*;

/// The schema of this tutorial.
pub const SCHEMA: &str = include_str!("../schemas/batching.graphqls");
/// The Rust types that `build.rs` generates for the schema.
pub mod schema {
    include!(concat!(env!("OUT_DIR"), "/batching.rs"));
}

/// Stands for another service, and counts the calls.
#[derive(Default)]
pub struct Catalog {
    /// How often the node resolver of `Product` ran.
    pub product_calls: AtomicUsize,
    /// How often prices were fetched.
    pub price_calls: AtomicUsize,
    /// How often the resolver of `Product.stock` ran.
    pub stock_calls: AtomicUsize,
}

/// The tenant module of this tutorial. Its resolvers share the catalog.
pub fn module(catalog: Arc<Catalog>) -> Result<TenantModule> {
    tenant_module!("products", Services::default().with(catalog))
}

/// Refers to products by their IDs. The node resolver loads them.
#[resolver]
async fn products(ctx: FieldContext<query::Products>) -> FieldResult<query::Products> {
    ctx.arguments().ids()?.into_iter().map(|id| ctx.node_ref(&GlobalID::new(id))).collect()
}

/// Gets all products of a request at once, each of them one time.
#[resolver]
async fn product_node(contexts: BatchNodeContext<Product>, catalog: &Catalog) -> BatchNodeResult<Product> {
    catalog.product_calls.fetch_add(1, Ordering::Relaxed);
    // The type has `isSelective: true`, so the resolver can leave out what nobody selects.
    let needs_prices = selections(&contexts)?.contains(product::Price)?;
    if needs_prices {
        catalog.price_calls.fetch_add(1, Ordering::Relaxed);
    }
    contexts.resolve_each(|ctx| {
        let id = ctx.id().internal_id();
        if id.starts_with('x') {
            return Err(Throwable::message(format!("Product not found: {id}")));
        }
        let product = Product::builder(ctx).id(ctx.id().clone()).name(format!("Product {id}"));
        if needs_prices { product.price(id.len() as f64) } else { product }.build()
    })
}

/// Resolves `Product.stock` for all products of a request at once.
#[resolver(object = "id")]
async fn stock(contexts: BatchFieldContext<product::Stock>, catalog: &Catalog) -> BatchFieldResult<product::Stock> {
    catalog.stock_calls.fetch_add(1, Ordering::Relaxed);
    let products = contexts.object_values().await?;
    contexts.resolve_with(products, |_, product| Ok(product.id_or_throw()?.internal_id().len() as i32 * 10))
}
