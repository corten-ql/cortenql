// Ported from DataLoaderTest.kt and DataLoaderCreationTest.kt in
// core/shared/dataloader/src/test/kotlin/viaduct/dataloader
use std::collections::HashMap;
use std::fmt::Debug;
use std::sync::{Arc, Mutex};

use viaduct_errors::throwable::Throwable;

use crate::dataloader::data_loader::*;
use crate::dataloader::data_loader_stats_collector::{DataLoaderStatsCollector, InstrumentationDebugFn};
use crate::dataloader::internal_data_loader::*;
use crate::dataloader::next_tick_dispatcher::{NextTickDispatcher, NextTickDispatchingContext};

#[derive(Default)]
struct Stats(Mutex<Vec<String>>);
impl Stats {
    fn push(&self, info: &DataLoaderInfo, event: String) {
        self.0.lock().unwrap().push(format!("{} {event}", info.loader_name));
    }
}
impl DataLoaderStatsCollector for Stats {
    fn log_total_key_count(&self, info: &DataLoaderInfo, key_count: usize) {
        self.push(info, format!("total {key_count}"));
    }
    fn log_default_load(&self, info: &DataLoaderInfo, keys: &[&dyn Debug], _: &NextTickDispatchingContext) {
        self.push(info, format!("default {keys:?}"));
    }
    fn log_actual_loads(&self, info: &DataLoaderInfo, keys: &[&dyn Debug], _: &NextTickDispatchingContext) {
        self.push(info, format!("actual {keys:?}"));
    }
    fn log_load_schedule_latency(&self, info: &DataLoaderInfo, _: u64, _: &NextTickDispatchingContext) {
        self.push(info, "scheduled".into());
    }
    fn log_load_total_latency(&self, info: &DataLoaderInfo, latency: u64, delay: u64, _: &NextTickDispatchingContext) {
        assert!(latency >= delay);
        self.push(info, "done".into());
    }
    fn register_instrumentation_debug(&self, _: &str, _: &DataLoaderInfo, _: InstrumentationDebugFn) {}
}

/// Loads the length of a string. Keys are cached without regard to case.
#[derive(Default)]
struct Lengths {
    stats: Option<Arc<Stats>>,
    immediate: bool,
    loads: Arc<Mutex<Vec<Vec<String>>>>,
}
impl BatchLoader for Lengths {
    type Key = String;
    type Value = usize;
    type CacheKey = String;
    fn internal_load<'a>(&'a self, keys: Vec<String>, _: BatchLoaderEnvironment<String>) -> LoadResult<'a, String, usize> {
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
    fn stats_collector(&self) -> Option<Arc<dyn DataLoaderStatsCollector>> {
        self.stats.clone().map(|s| s as Arc<dyn DataLoaderStatsCollector>)
    }
    fn should_use_immediate_dispatch(&self) -> bool {
        self.immediate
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

#[tokio::test]
async fn test_stats_collector() {
    for (immediate, expected) in [
        (false, ["scheduled", "default [\"a\"]", "total 1", "done"]),
        (true, ["actual [\"a\"]", "default [\"a\"]", "total 1", "done"]),
    ] {
        let stats = Arc::new(Stats::default());
        let loader = Lengths { stats: Some(stats.clone()), immediate, ..Default::default() };
        let dispatcher = NextTickDispatcher::new(Default::default());
        let load = async move { DataLoader::new(loader).load("a".into(), None).await.unwrap() };
        assert_eq!(Some(1), dispatcher.spawn(load).await.unwrap());
        // The batch logs its latency after it has delivered the result.
        tokio::task::yield_now().await;
        let expected: Vec<String> = expected.iter().map(|e| format!("Lengths {e}")).collect();
        assert_eq!(expected, *stats.0.lock().unwrap());
    }
}
