// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/FetchUtils.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::internal_api::InternalApi;
use vd_shared_errors::exceptions::is_jvm_signal;

// Kotlin line 7
pub async fn fetch_or_null<T>(block: Box<dyn Fn() -> T>) -> Option<T> { todo!("translate CallExpression at Kotlin line 25") }

// Kotlin line 27
pub async fn fetch_or_default<T>(default: T, block: Box<dyn Fn() -> T>) -> T { todo!("translate TryExpression at Kotlin line 49") }
