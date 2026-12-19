//! The queue of the callbacks that wait for the next tick.
// Ported from core/shared/dataloader/src/main/kotlin/viaduct/dataloader/NextTickBatchQueue.kt
//
// Upstream moves items through a channel to a worker coroutine, so that enqueueing never
// blocks. A short critical section achieves the same without a worker.
use std::sync::{Mutex, MutexGuard};

use crate::dataloader::next_tick_dispatcher::{NextTickDispatchingContext, NextTickMetadata};

/// The items, and the number of the tick that they wait for.
struct State<T> {
    items: Vec<T>,
    tick_index: u32,
}

/// Collects items until the next flush.
pub struct NextTickBatchQueue<T>(Mutex<State<T>>);

impl<T> Default for NextTickBatchQueue<T> {
    fn default() -> Self {
        Self(Mutex::new(State { items: Vec::new(), tick_index: 0 }))
    }
}

impl<T> NextTickBatchQueue<T> {
    fn state(&self) -> MutexGuard<'_, State<T>> {
        self.0.lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Adds an item to the next flush.
    pub fn enqueue(&self, item: T) {
        self.state().items.push(item);
    }

    /// Takes everything enqueued so far. Empty flushes advance the tick as well.
    pub fn flush(&self, debug_info: NextTickMetadata) -> (Vec<T>, NextTickDispatchingContext) {
        let mut state = self.state();
        let tick_index = state.tick_index;
        state.tick_index += 1;
        let items = std::mem::take(&mut state.items);
        (items, NextTickDispatchingContext { tick_index, metadata: Some(debug_info) })
    }

    /// Drops everything enqueued so far.
    pub fn clear(&self) {
        let dropped = std::mem::take(&mut self.state().items);
        drop(dropped);
    }
}

/// Ported from NextTickBatchQueueTest.kt.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_multiple_rounds() {
        let queue = NextTickBatchQueue::default();
        let info = NextTickMetadata {
            dispatcher_name: "someName".into(),
            num_dispatched_runnables: 100,
            total_tick_delay_ns: 1000,
        };
        for (tick, round) in [vec!["Here", "What"], vec![], vec!["More", "Rounds"]].into_iter().enumerate() {
            round.iter().for_each(|i| queue.enqueue(*i));
            let (items, context) = queue.flush(info.clone());
            assert_eq!(round, items);
            assert_eq!(tick as u32, context.tick_index);
            assert_eq!(Some(info.clone()), context.metadata);
        }
    }
}
