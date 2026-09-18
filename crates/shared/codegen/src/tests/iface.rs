// Draft only. Source core/shared/codegen/src/test/kotlin/actualspkg/Iface.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 3
pub trait Iface<T> {
    fn read(&self) -> T;
    fn write(&self, t: T) -> bool;
}

// Kotlin line 9
pub trait CovariantRead {
    fn read(&self) -> CharSequence;
}

// Kotlin line 13
pub trait StringRead {
    fn read(&self) -> String;
}
