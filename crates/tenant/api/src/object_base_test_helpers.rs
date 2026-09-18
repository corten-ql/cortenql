// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/internal/ObjectBaseTestHelpers.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;

// Kotlin line 5
pub struct ObjectBaseTestHelpers {

}

impl ObjectBaseTestHelpers {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn put_with_alias<T, R>(&self, builder: R, name: String, alias: String, value: Option<KotlinAny>) -> R {
        builder.put(name, value, alias);
        return builder;
    }
}

// Kotlin line 25
pub fn put_with_alias<T, Builder>(receiver: Builder, name: String, alias: String, value: Option<KotlinAny>) -> Builder {
    put(name, value, alias);
    return self;
}
