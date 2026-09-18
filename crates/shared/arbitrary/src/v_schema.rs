// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/VSchema.kt
use std::collections::{HashMap, HashSet};
use vd_shared_apiannotations::visible_for_test::VisibleForTest;
use crate::config::Config;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;

// Kotlin line 13
pub fn v_schema(receiver: Companion, config: Config) -> Arb<VSchema> { Arb::graph_ql_schema(config)::todo!("translate CallExpression at Kotlin line 14") }

// Kotlin line 16
pub fn v_schema_type_expr(receiver: Companion, config: Config) -> Arb<TypeExpr<KotlinAny>> { v_schema(config).todo!("translate CallExpression at Kotlin line 20").todo!("translate CallExpression at Kotlin line 21") }
