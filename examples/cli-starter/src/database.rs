//! Stands for a database. It forgets everything when the program ends.
use std::collections::BTreeMap;
use std::sync::Mutex;

#[derive(Clone)]
pub struct BookRow {
    pub title: String,
    pub author: String,
    pub year: i32,
}

#[derive(Default)]
pub struct Database(Mutex<Tables>);
#[derive(Default)]
struct Tables {
    books: BTreeMap<u32, BookRow>,
    last_id: u32,
}

impl Database {
    pub fn with_examples() -> Self {
        let database = Self::default();
        database.add("The C Programming Language", "Brian Kernighan", 1978);
        database.add("The Rust Programming Language", "Steve Klabnik", 2018);
        database
    }
    pub fn ids(&self) -> Vec<String> {
        self.0.lock().unwrap().books.keys().map(u32::to_string).collect()
    }
    pub fn get(&self, id: &str) -> Option<BookRow> {
        self.0.lock().unwrap().books.get(&id.parse().ok()?).cloned()
    }
    /// Gives the ID of the new book.
    pub fn add(&self, title: &str, author: &str, year: i32) -> String {
        let mut tables = self.0.lock().unwrap();
        tables.last_id += 1;
        let id = tables.last_id;
        tables.books.insert(id, BookRow { title: title.into(), author: author.into(), year });
        id.to_string()
    }
    pub fn remove(&self, id: &str) -> bool {
        id.parse().is_ok_and(|id: u32| self.0.lock().unwrap().books.remove(&id).is_some())
    }
}
