//! Measurements of one tick, which travel with the batches that the tick dispatches.
// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/NextTickDebug.kt
use std::sync::{Mutex, MutexGuard};
use std::time::Instant;

use crate::dataloader::next_tick_dispatcher::NextTickMetadata;

/// Counts the runs of one tick and measures how long the tick took.
#[derive(Debug)]
pub struct NextTickDebug {
    next_tick_dispatcher_name: String,
    /// When the first run of the tick was dispatched, and the number of runs since the last reset.
    tick: Mutex<(Option<Instant>, u64)>,
}

impl NextTickDebug {
    /// `next_tick_dispatcher_name` appears in the metadata.
    pub fn new(next_tick_dispatcher_name: impl Into<String>) -> Self {
        Self { next_tick_dispatcher_name: next_tick_dispatcher_name.into(), tick: Mutex::new((None, 0)) }
    }

    fn tick(&self) -> MutexGuard<'_, (Option<Instant>, u64)> {
        self.tick.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Counts a run, and starts the clock if it is the first of a tick.
    pub fn on_runnable_dispatch(&self) {
        let mut tick = self.tick();
        tick.0.get_or_insert_with(Instant::now);
        tick.1 += 1;
    }

    /// The measurements since the last call. Resets them for the next tick.
    /// A delay of -1 means that nothing was dispatched since the last call.
    pub fn get_next_tick_metadata_and_reset(&self) -> NextTickMetadata {
        let (start, runs) = std::mem::take(&mut *self.tick());
        NextTickMetadata {
            dispatcher_name: self.next_tick_dispatcher_name.clone(),
            num_dispatched_runnables: runs,
            total_tick_delay_ns: start.map_or(-1, |s| s.elapsed().as_nanos() as i64),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::NextTickDebug;

    #[test]
    fn concurrent_dispatches_are_counted_and_reset_between_ticks() {
        let debug = NextTickDebug::new("name");
        std::thread::scope(|s| {
            for _ in 0..4 {
                s.spawn(|| (0..250).for_each(|_| debug.on_runnable_dispatch()));
            }
        });
        let first = debug.get_next_tick_metadata_and_reset();
        assert_eq!(("name", 1000), (&*first.dispatcher_name, first.num_dispatched_runnables));
        assert!(first.total_tick_delay_ns >= 0);
        let second = debug.get_next_tick_metadata_and_reset();
        assert_eq!((0, -1), (second.num_dispatched_runnables, second.total_tick_delay_ns));
    }
}
