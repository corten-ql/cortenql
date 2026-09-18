// Draft only. Source core/service/api/src/test/kotlin/viaduct/service/api/spi/NaiveCodeInjectorFixtures.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 5
pub struct GoodFixture {
    pub f: i32,
}

impl GoodFixture {
    pub fn new() -> Self {
        Self { f: 1 }
    }
}

// Kotlin line 9
pub struct BadFixtureNotAccessible {
    pub f: i32,
}

impl BadFixtureNotAccessible {
    pub fn new() -> Self {
        Self { f: 2 }
    }
}

// Kotlin line 13
pub struct BadFixtureNoNoArgs {
    pub arg: i32,
    pub f: Inferred,
}

impl BadFixtureNoNoArgs {
    pub fn new(arg: i32) -> Self {
        Self { arg, f: arg }
    }
}

// Kotlin line 19
pub trait BadFixtureInterface {

}

// Kotlin line 21
pub struct BadFixtureKey {

}

impl BadFixtureKey {
    pub fn new() -> Self {
        Self {  }
    }
}
