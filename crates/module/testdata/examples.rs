// What the examples in the documentation of this package refer to. Each example includes this file in a line that
// the documentation does not show, so `cargo test` compiles it.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use cortenql::prelude::*;
// Until the crate `cortenql` has the new name.
#[allow(unused_imports)]
use cortenql::Throwable as Error;
use schema::*;

mod schema {
    cortenql::schema!("../module/testdata/examples.graphqls");
}

#[derive(Default)]
struct Database {
    users: Mutex<BTreeMap<String, (String, String)>>,
}
impl Database {
    fn add(&self, firstname: &str, lastname: &str) -> String {
        let mut users = self.users.lock().unwrap();
        let id = users.len().to_string();
        users.insert(id.clone(), (firstname.to_owned(), lastname.to_owned()));
        id
    }
    async fn count_posts(&self, authors: &[String]) -> Result<BTreeMap<String, i32>> {
        Ok(authors.iter().map(|author| (author.clone(), 0)).collect())
    }
}

struct Characters(BTreeMap<String, String>);
impl Characters {
    fn all(&self) -> Vec<(String, String)> {
        self.0.clone().into_iter().collect()
    }
    fn get(&self, id: &str) -> Option<&String> {
        self.0.get(id)
    }
}

pub struct FilmCastData {
    character_ids: Vec<String>,
}
