//! Resolvers that get several objects or nodes at once, to fetch them with one call.
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use schema::*;
use viaduct::tenant_api::batching::selections;
use viaduct::tenant_api::global_id::GlobalID;
use viaduct::tenant_api::input::NoArguments;
use viaduct::tenant_api::resolver::{BatchFieldResolver, BatchNodeResolver, FieldResolver, NodeResults, Requirements};
use viaduct::tenant_api::resolver_context::{FieldContext, NodeContext};
use viaduct::tenant_api::{Result, Throwable};
use viaduct::tenant_runtime::registration::Services;
use viaduct::tenant_runtime::tenant_module::TenantModule;
use viaduct::tenant_runtime::{resolver, tenant_module};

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
struct Products;
#[resolver]
impl FieldResolver<query::Products> for Products {
    async fn resolve(&self, ctx: FieldContext<query::Products>) -> Result<Vec<Product>> {
        ctx.arguments().ids()?.into_iter().map(|id| ctx.node_ref(&GlobalID::new(id))).collect()
    }
}

/// Gets all products of a request at once, each of them one time.
struct ProductNode {
    catalog: Arc<Catalog>,
}
#[resolver(catalog)]
impl BatchNodeResolver<Product> for ProductNode {
    async fn batch_resolve(&self, contexts: Vec<NodeContext<Product>>) -> Result<NodeResults<Product>> {
        self.catalog.product_calls.fetch_add(1, Ordering::Relaxed);
        // The type has `isSelective: true`, so the resolver can leave out what nobody selects.
        let needs_prices = selections(&contexts)?.contains(product::Price)?;
        if needs_prices {
            self.catalog.price_calls.fetch_add(1, Ordering::Relaxed);
        }
        let product = |ctx: &NodeContext<Product>| {
            let id = ctx.id().internal_id();
            if id.starts_with('x') {
                return Err(Throwable::message(format!("Product not found: {id}")));
            }
            let product = Product::builder(ctx).id(ctx.id().clone()).name(format!("Product {id}"));
            if needs_prices { product.price(id.len() as f64) } else { product }.build()
        };
        Ok(contexts.into_iter().map(|ctx| (ctx.clone(), product(&ctx))).collect())
    }
}

/// Resolves `Product.stock` for all products of a request at once.
struct Stock {
    catalog: Arc<Catalog>,
}
#[resolver(catalog)]
impl BatchFieldResolver<product::Stock> for Stock {
    fn requires(&self) -> Requirements<NoArguments> {
        Requirements::object("id")
    }
    /// The results have the order of the contexts.
    async fn batch_resolve(&self, contexts: Vec<FieldContext<product::Stock>>) -> Result<Vec<Result<i32>>> {
        self.catalog.stock_calls.fetch_add(1, Ordering::Relaxed);
        let mut results = vec![];
        for ctx in contexts {
            let id = ctx.object_value().await?.id_or_throw()?;
            results.push(Ok(id.internal_id().len() as i32 * 10));
        }
        Ok(results)
    }
}
