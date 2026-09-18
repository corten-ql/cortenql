// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/common/RandomSourceExt.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 9
pub fn sample_weight(receiver: RandomSource, weight: f64) -> bool { todo!("translate WhenExpression at Kotlin line 14") }

// Kotlin line 20
pub fn count(receiver: RandomSource, weight: CompoundingWeight) -> i32 {
    todo!("translate NamedFunction at Kotlin line 25");
    return loop_(0);
}

// Kotlin line 36
pub async fn maybe_delay(receiver: RandomSource, latency_millis: LongRange) {
    if latency_millis.last > 0 {
        let latency_ms = Arb::long(latency_millis)::next(self);
        delay(latency_ms);
    };
}

// Kotlin line 44
pub fn fork(receiver: RandomSource) -> RandomSource { RandomSource::seeded(random.next_long()) }
