//! The service of the page about subscriptions, as a module of an app would have it.
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use cortenql::prelude::*;
use futures_util::stream::{self, BoxStream, StreamExt};
use tokio::sync::broadcast;

use schema::{subscription, Book};

cortenql::module!();

/// How many copies there are of each book.
pub struct Stock {
    copies: Mutex<HashMap<String, i32>>,
    sold: broadcast::Sender<String>,
}
// ANCHOR: source
impl Stock {
    /// Sells a copy, and tells everybody who listens which book it was. Does nothing if there is no such book.
    pub fn sell(&self, isbn: &str) {
        match self.copies.lock().unwrap().get_mut(isbn) {
            Some(copies) => *copies -= 1,
            None => return,
        }
        // It is not a problem if nobody listens.
        _ = self.sold.send(isbn.to_owned());
    }
    /// The ISBN of each book that is sold from now on.
    fn sales(&self) -> BoxStream<'static, String> {
        stream::unfold(self.sold.subscribe(), |mut sold| async { Some((sold.recv().await.ok()?, sold)) }).boxed()
    }
}
// ANCHOR_END: source

// ANCHOR: subscription
#[resolver]
async fn stock_changed(
    ctx: SubscriptionContext<subscription::StockChanged>,
    stock: &Stock,
) -> SubscriptionResult<subscription::StockChanged> {
    let isbn = ctx.arguments().isbn()?;
    let sales = stock.sales().filter(move |sold| std::future::ready(*sold == isbn));
    Ok(sales.map(move |isbn| ctx.node_ref(&GlobalID::new(isbn))).boxed())
}
// ANCHOR_END: subscription

#[resolver]
async fn book_node(ctx: NodeContext<Book>, stock: &Stock) -> NodeResult<Book> {
    let isbn = ctx.id().internal_id();
    // No `unwrap` on the book: a panic while the lock is held would make every later `lock()` fail.
    let copies = stock.copies.lock().unwrap().get(isbn).copied();
    let copies = copies.ok_or_else(|| Throwable::message(format!("There is no book {isbn}")))?;
    Book::builder(&ctx).id(ctx.id().clone()).title("Tides").copies(copies).build()
}

/// The service of this page, and its stock.
pub async fn service() -> Result<(CortenQL, Arc<Stock>)> {
    let copies = Mutex::new(HashMap::from([("111".to_owned(), 5), ("222".to_owned(), 3)]));
    let stock = Arc::new(Stock { copies, sold: broadcast::channel(16).0 });
    Ok((compose([module().with_service(stock.clone())])?.build().await?, stock))
}
