// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/DataLoaderInstrumentationFactory.kt
use std::sync::Arc;

use crate::dataloader::data_loader::DataLoaderInfo;
use crate::dataloader::data_loader_instrumentation::{DataLoaderInstrumentation, DefaultInstrumentation};
use crate::dataloader::data_loader_stats_collector::DataLoaderStatsCollector;

#[derive(Clone)]
pub struct DataLoaderInstrumentationArgs {
    pub data_loader_info: DataLoaderInfo,
    pub stats_collector: Option<Arc<dyn DataLoaderStatsCollector>>,
}

pub trait DataLoaderInstrumentationFactory: Send + Sync {
    fn data_loader_instrumentation(
        &self,
        args: DataLoaderInstrumentationArgs,
    ) -> Arc<dyn DataLoaderInstrumentation>;
}

#[derive(Debug, Clone, Copy, Default)]
pub struct NoopInstrumentationFactory;
impl DataLoaderInstrumentationFactory for NoopInstrumentationFactory {
    fn data_loader_instrumentation(
        &self,
        _args: DataLoaderInstrumentationArgs,
    ) -> Arc<dyn DataLoaderInstrumentation> {
        Arc::new(DefaultInstrumentation)
    }
}
