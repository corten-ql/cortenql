// Draft only. Source core/tenant/tutorials/src/test/kotlin/viaduct/tenant/tutorial12/ConnectionsFeatureAppTest.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::resolver::Resolver;
use vd_tenant_api::offset_cursor::OffsetCursor;
use vd_shared_apiannotations::experimental_api::ExperimentalApi;

// Kotlin line 14
pub struct ConnectionsFeatureAppTest {

}

impl ConnectionsFeatureAppTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn from_list_first_page_returns_requested_count_with_has_next_page_true(&self) {
        execute("{ books(first: 3) { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 165");
    }

    pub fn from_list_backward_pagination_with_last_returns_final_items(&self) {
        execute("{ books(last: 2) { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 185");
    }

    pub fn from_list_after_cursor_advances_the_window(&self) {
        let after = OffsetCursor::from_offset(2)::value;
        execute(format!("{ books(first: 2, after: \"{}\") { edges { node { title } } pageInfo { hasNextPage hasPreviousPage } } }", after)).todo!("translate CallExpression at Kotlin line 205");
    }

    pub fn from_edges_reason_field_reflects_the_genre_filter(&self) {
        execute("{ booksByGenre(genre: FICTION, first: 2) { edges { reason node { title } } pageInfo { hasNextPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 226");
    }

    pub fn from_edges_has_next_page_false_when_all_matching_edges_fit_on_one_page(&self) {
        execute("{ booksByGenre(genre: SCIENCE, first: 10) { edges { reason node { title } } pageInfo { hasNextPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 248");
    }

    pub fn from_slice_offset_limit_returns_all_highlighted_books_when_page_is_large(&self) {
        execute("{ highlightedBooks(first: 10) { edges { node { title } } pageInfo { hasNextPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 272");
    }

    pub fn from_slice_offset_limit_has_next_page_true_when_more_items_remain(&self) {
        execute("{ highlightedBooks(first: 2) { edges { node { title } } pageInfo { hasNextPage } } }".to_owned()).todo!("translate CallExpression at Kotlin line 289");
    }
}

pub struct ConnectionsFeatureAppTest_Companion {
    pub all_books: Inferred,
}

impl ConnectionsFeatureAppTest_Companion {
    pub fn new() -> Self {
        Self { all_books: vec![BookData::new("b1".to_owned(), "Dune".to_owned(), "FICTION".to_owned(), 1965), BookData::new("b2".to_owned(), "The Selfish Gene".to_owned(), "SCIENCE".to_owned(), 1976), BookData::new("b3".to_owned(), "Foundation".to_owned(), "FICTION".to_owned(), 1951), BookData::new("b4".to_owned(), "A Brief History of Time".to_owned(), "SCIENCE".to_owned(), 1988), BookData::new("b5".to_owned(), "The Hitchhiker's Guide".to_owned(), "FICTION".to_owned(), 1979), BookData::new("b6".to_owned(), "Thinking, Fast and Slow".to_owned(), "NON_FICTION".to_owned(), 2011), BookData::new("b7".to_owned(), "Ender's Game".to_owned(), "FICTION".to_owned(), 1985)] }
    }

    pub fn highlighted_books(&self, offset: i32, limit: i32) -> Vec<BookData> { self.all_books.todo!("translate CallExpression at Kotlin line 82").drop(offset).take(limit) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ConnectionsFeatureAppTest_Companion_BookData {
    pub id: String,
    pub title: String,
    pub genre: String,
    pub year: i32,
}

impl ConnectionsFeatureAppTest_Companion_BookData {
    pub fn new(id: String, title: String, genre: String, year: i32) -> Self {
        Self { id, title, genre, year }
    }
}

pub struct ConnectionsFeatureAppTest_BookNodeResolver {

}

impl ConnectionsFeatureAppTest_BookNodeResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> Book {
        let item = ALL_BOOKS::todo!("translate CallExpression at Kotlin line 90");
        return Book::Builder::new(ctx)::id(ctx.id)::title(item.title)::genre(Genre::value_of(item.genre))::year(item.year)::build();
    }
}

pub struct ConnectionsFeatureAppTest_BooksResolver {

}

impl ConnectionsFeatureAppTest_BooksResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> BookConnection { BookConnection::todo!("translate CallExpression at Kotlin line 107") }
}

pub struct ConnectionsFeatureAppTest_BooksByGenreResolver {

}

impl ConnectionsFeatureAppTest_BooksByGenreResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> BookConnection {
        let genre = ctx.arguments.genre;
        let offset_limit = ctx.arguments.to_offset_limit();
        let filtered = ALL_BOOKS::todo!("translate CallExpression at Kotlin line 124");
        let fetched = filtered.drop(offset_limit.offset).take(offset_limit.limit + 1);
        let has_next_page = fetched.len() > offset_limit.limit;
        let page = fetched.take(offset_limit.limit);
        let edges = page.todo!("translate CallExpression at Kotlin line 128");
        return BookConnection::Builder::new(ctx)::from_edges(edges, has_next_page, offset_limit.offset > 0)::build();
    }
}

pub struct ConnectionsFeatureAppTest_HighlightedBooksResolver {

}

impl ConnectionsFeatureAppTest_HighlightedBooksResolver {
    pub fn new() -> Self {
        Self {  }
    }

    pub async fn resolve(&self, ctx: Context) -> BookConnection {
        let offset_limit = ctx.arguments.to_offset_limit();
        let fetched = highlighted_books(offset_limit.offset, offset_limit.limit + 1);
        let has_next_page = fetched.len() > offset_limit.limit;
        return BookConnection::Builder::new(ctx)::todo!("translate CallExpression at Kotlin line 153")::build();
    }
}
