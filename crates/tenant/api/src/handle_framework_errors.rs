// Draft only. Source core/tenant/api/src/main/kotlin/viaduct/api/mapping/HandleFrameworkErrors.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::attribution::Attribution;
use vd_shared_apiannotations::attribution_context::AttributionContext;
use vd_shared_errors::exceptions::handle_framework_errors;
use vd_shared_mapping::conv::Conv;

// Kotlin line 8
pub fn handle_framework_errors<From, To>(receiver: Conv<From, To>, message: String) -> Conv<From, To> { Conv::new(todo!("translate LambdaExpression at Kotlin line 15"), todo!("translate LambdaExpression at Kotlin line 16")) }

// Kotlin line 19
fn apply_forward<From, To>(conv: Conv<From, To>, from: From) -> To { conv(from) }

// Kotlin line 25
fn apply_inverse<From, To>(conv: Conv<From, To>, to: To) -> From { conv.invert(to) }
