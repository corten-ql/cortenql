// Ported from core/shared/utils/src/main/kotlin/viaduct/utils/collections/AsyncExtensions.kt
use std::collections::BTreeMap;
use std::future::Future;
use std::pin::Pin;
use std::task::{Context, Poll};

use futures_util::future::{join, ready, Join, Ready};
use futures_util::stream::{FuturesUnordered, Stream};

/// Upstream's default for `parallelWorkers`.
pub const DEFAULT_PARALLEL_WORKERS: usize = 10;

/// Runs `block` over the input, with at most `parallel_workers` operations in flight, and
/// yields the results in input order.
///
/// At most `max_read_ahead` inputs are started but not yet yielded, so one slow item bounds
/// how far the others run ahead. The operations are concurrent on the polling task. Spawn
/// inside `block` to use several threads. To stop on failure, return a `Result` and collect
/// with `TryStreamExt`. Dropping the stream cancels the rest.
pub fn parallel_map<I, F, Fut>(
    input: I,
    parallel_workers: usize,
    max_read_ahead: usize,
    block: F,
) -> ParallelMap<I::IntoIter, F, Fut>
where
    I: IntoIterator,
    F: FnMut(I::Item) -> Fut,
    Fut: Future,
{
    assert!(
        max_read_ahead >= parallel_workers,
        "maxReadAhead: {max_read_ahead} should be greater than or equal to {parallel_workers}"
    );
    ParallelMap {
        input: input.into_iter(),
        block,
        parallel_workers,
        max_read_ahead,
        running: FuturesUnordered::new(),
        finished: BTreeMap::new(),
        next_input: 0,
        next_output: 0,
    }
}

pub struct ParallelMap<I, F, Fut: Future> {
    input: I,
    block: F,
    parallel_workers: usize,
    max_read_ahead: usize,
    running: FuturesUnordered<Join<Ready<usize>, Fut>>,
    finished: BTreeMap<usize, Fut::Output>,
    next_input: usize,
    next_output: usize,
}

// Nothing here is structurally pinned. `FuturesUnordered` pins its futures on the heap.
impl<I, F, Fut: Future> Unpin for ParallelMap<I, F, Fut> {}

impl<I, F, Fut> Stream for ParallelMap<I, F, Fut>
where
    I: Iterator,
    F: FnMut(I::Item) -> Fut,
    Fut: Future,
{
    type Item = Fut::Output;

    fn poll_next(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Option<Self::Item>> {
        let this = self.get_mut();
        loop {
            if let Some(result) = this.finished.remove(&this.next_output) {
                this.next_output += 1;
                return Poll::Ready(Some(result));
            }
            while this.running.len() < this.parallel_workers
                && this.next_input - this.next_output < this.max_read_ahead
            {
                let Some(item) = this.input.next() else { break };
                this.running.push(join(ready(this.next_input), (this.block)(item)));
                this.next_input += 1;
            }
            match Pin::new(&mut this.running).poll_next(cx) {
                Poll::Ready(Some((index, result))) => {
                    this.finished.insert(index, result);
                }
                Poll::Ready(None) => return Poll::Ready(None),
                Poll::Pending => return Poll::Pending,
            }
        }
    }
}
