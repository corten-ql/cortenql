//! This file has the name of its package, so its Rust path is that of the library. What it registers must not become a
//! part of the module.
use std::sync::Arc;

use cortenql::prelude::*;
use cortenql_subscriptions_test::{module, schema::query, BookNews, Loads};
use tokio::sync::broadcast;

#[resolver]
async fn another_book(_: FieldContext<query::Book>) -> FieldResult<query::Book> {
    Ok(None)
}

#[tokio::test]
async fn the_module_has_only_its_own_resolvers() {
    let news = Arc::new(BookNews(broadcast::channel(1).0));
    let service = compose([module().with_service(news).with_service(Arc::<Loads>::default())]);
    service.unwrap().build().await.unwrap();
}
