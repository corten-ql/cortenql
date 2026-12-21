// Ported from DataLoaderTest.kt and DataLoaderCreationTest.kt in
// core/shared/dataloader/src/test/kotlin/viaduct/dataloader
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use cortenql_errors::throwable::Throwable;

use crate::dataloader::data_loader::*;
use crate::dataloader::internal_data_loader::*;
use crate::dataloader::next_tick_dispatcher::NextTickDispatcher;

/// Loads the length of a string. Keys are cached without regard to case.
#[derive(Default)]
struct Lengths {
    loads: Arc<Mutex<Vec<Vec<String>>>>,
}
impl BatchLoader for Lengths {
    type Key = String;
    type Value = usize;
    type CacheKey = String;
    fn internal_load<'a>(
        &'a self,
        keys: Vec<String>,
        _: BatchLoaderEnvironment<String>,
    ) -> LoadResult<'a, String, usize> {
        self.loads.lock().unwrap().push(keys.clone());
        Box::pin(async move {
            let load = |k: String| match k.as_str() {
                "bad" => (k, Err(Throwable::message("bad key"))),
                _ => (k.clone(), Ok(Some(k.len()))),
            };
            Ok(keys.into_iter().filter(|k| k != "missing").map(load).collect::<HashMap<_, _>>())
        })
    }
    fn cache_keys(&self) -> CacheKeys<String, String> {
        CacheKeys { cache_key: Arc::new(|k| k.to_lowercase()), matches: None, match_candidate: None }
    }
}
fn keys(keys: &[&str]) -> Vec<String> {
    keys.iter().map(|k| (*k).to_owned()).collect()
}

#[tokio::test]
async fn loads_by_custom_cache_key_with_errors_per_key() {
    let task = NextTickDispatcher::new(Default::default()).spawn(async {
        let loader = DataLoader::new(Lengths::default());
        let values = loader.load_many(keys(&["One", "ONE", "three", "missing"]), vec![]).await;
        assert_eq!(vec![Some(3), Some(3), Some(5), None], values.unwrap());
        let (bad, good) = tokio::join!(loader.load("bad".into(), None), loader.load("x".into(), None));
        assert!(bad.unwrap_err().to_string().contains("bad key"));
        assert_eq!(Some(1), good.unwrap());
        let expected = vec![keys(&["One", "three", "missing"]), keys(&["bad", "x"])];
        assert_eq!(expected, *loader.loader().loads.lock().unwrap());
    });
    task.await.unwrap();
}
