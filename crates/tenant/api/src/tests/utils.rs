// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/mapping/utils.kt
use std::collections::{HashMap, HashSet};
use crate::type_::Type;
use crate::selection_set::SelectionSet;
use crate::composite_output::CompositeOutput;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_tenant_runtime::selection_set_impl::SelectionSetImpl;

// Kotlin line 11
pub fn mk_selection_set<T>(schema: EngineSchema, type_: Type<T>, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> SelectionSet<T> { SelectionSetImpl::new(type_, create_engine_selection_set(SelectionsParser::parse(type_.name, selections), schema, variables)) }
