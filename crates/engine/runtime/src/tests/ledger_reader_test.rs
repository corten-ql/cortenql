// Draft only. Source core/engine/runtime/src/test/kotlin/viaduct/engine/runtime/mat/LedgerReaderTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::util_63014771::as_viaduct_schema;
use vd_engine_api::engine_execution_context::EngineExecutionContext;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::object_engine_result::ObjectEngineResult;

// Kotlin line 23
pub struct LedgerReaderTest {

}

impl LedgerReaderTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn ready_reads_preserve_reader_preparation_failures(&self) {
        let failure = IllegalStateException::new("failed reader".to_owned());
        assert_same(failure, todo!("translate CallExpression at Kotlin line 27").exception_or_null());
    }

    pub fn ready_reads_distinguish_unavailable_sources_null_objects_and_missing_ancestors(&self) {
        let schema = "type Root { value: String }".to_owned().as_viaduct_schema;
        let type_ = schema.object_type("Root".to_owned());
        let key = ObjectEngineResult::Key::new("value".to_owned(), "selected".to_owned());
        let data = ResolvedEngineObjectData::new(type_, map_of(todo!("translate BinaryExpression at Kotlin line 35")));
        todo!("translate ForExpression at Kotlin line 36");
        let reader = LedgerReader::new(todo!("translate CallExpression at Kotlin line 51"), MatPath::new(type_), KeyTree::empty, MaterializedFieldValueReader::default);
        assert_null(reader.read_if_ready(key));
    }

    pub fn a_ledger_does_not_claim_coverage_unless_it_overrides_covers(&self) {
        assert_false(todo!("translate CallExpression at Kotlin line 445").covers(KeyTree::empty));
    }

    fn object_type(&self, name: String) -> GraphQLObjectType { todo!("translate PostfixExpression at Kotlin line 448") }

    fn resolving_ledger(&self, source_for: Box<dyn Fn(MatPath, Key) -> Option<EngineObjectData>>) -> MockLedger { todo!("translate CallExpression at Kotlin line 450") }
}

pub struct LedgerReaderTest_CanFetch {

}

impl LedgerReaderTest_CanFetch {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn matches_the_exact_response_key_and_arguments(&self) {
        let schema = "type Root { value(x: Int!): String }".to_owned().as_viaduct_schema;
        let root_type = schema.object_type("Root".to_owned());
        let selected_key = ObjectEngineResult::Key::new("value".to_owned(), "selected".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 65")));
        let stale_key = ObjectEngineResult::Key::new("value".to_owned(), "selected".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 71")));
        let reader = LedgerReader::new(todo!("translate CallExpression at Kotlin line 74"), MatPath::new(root_type), KeyTree::todo!("translate CallExpression at Kotlin line 76"), MaterializedFieldValueReader::default);
        assert!(reader.can_fetch(selected_key));
        assert_false(reader.can_fetch(stale_key));
    }

    pub fn matches_fields_at_an_embedded_path(&self) {
        let schema = "type Root { child: Child } type Child { name: String }".to_owned().as_viaduct_schema;
        let root_type = schema.object_type("Root".to_owned());
        let child_type = schema.object_type("Child".to_owned());
        let child_key = ObjectEngineResult::Key::new("child".to_owned());
        let name_key = ObjectEngineResult::Key::new("name".to_owned());
        let path = MatPath::new(root_type, vec![MatPath::Segment::new(child_type, child_key)]);
        let reader = LedgerReader::new(todo!("translate CallExpression at Kotlin line 98"), path, KeyTree::todo!("translate CallExpression at Kotlin line 100"), MaterializedFieldValueReader::default);
        assert!(reader.can_fetch(name_key));
        assert_false(reader.can_fetch(ObjectEngineResult::Key::new("name".to_owned(), "other".to_owned())));
    }
}

pub struct LedgerReaderTest_FetchOrNull {

}

impl LedgerReaderTest_FetchOrNull {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn reads_the_schema_field_when_the_response_key_has_an_alias(&self) { todo!("translate CallExpression at Kotlin line 117") }

    pub fn custom_reader_selects_the_response_key_from_the_matching_materialization(&self) { todo!("translate CallExpression at Kotlin line 146") }

    pub fn default_reader_distinguishes_a_null_field_from_a_missing_field(&self) { todo!("translate CallExpression at Kotlin line 171") }

    pub fn schema_field_key_does_not_collide_with_another_response_key(&self) { todo!("translate CallExpression at Kotlin line 193") }

    pub fn argument_key_selects_the_matching_materialization(&self) { todo!("translate CallExpression at Kotlin line 230") }

    pub fn reads_an_embedded_object(&self) { todo!("translate CallExpression at Kotlin line 261") }

    pub fn returns_null_for_a_null_materialization(&self) { todo!("translate CallExpression at Kotlin line 294") }

    pub fn reports_a_missing_source_without_reading_the_field(&self) { todo!("translate CallExpression at Kotlin line 315") }
}

pub struct LedgerReaderTest_Failed {

}

impl LedgerReaderTest_Failed {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn claims_fields_so_failures_are_reported_when_read(&self) {
        let reader = LedgerReader::failed(RuntimeException::new("materialization failed".to_owned()));
        assert!(reader.can_fetch(ObjectEngineResult::Key::new("name".to_owned())));
    }

    pub fn rethrows_the_preparation_failure(&self) { todo!("translate CallExpression at Kotlin line 344") }
}

pub struct LedgerReaderTest_RootNodeId {

}

impl LedgerReaderTest_RootNodeId {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn is_read_without_a_ledger_lookup(&self) { todo!("translate CallExpression at Kotlin line 360") }

    pub fn reads_the_aliased_field_instead_of_the_root_node_id(&self) { todo!("translate CallExpression at Kotlin line 380") }

    pub fn is_not_used_for_embedded_objects(&self) { todo!("translate CallExpression at Kotlin line 410") }
}

pub struct LedgerReaderTest_MockLedger {
    source_for: Box<dyn Fn(MatPath, Key) -> Source>,
    pub resolve_source_requests: Inferred,
}

impl LedgerReaderTest_MockLedger {
    pub fn new(source_for: Box<dyn Fn(MatPath, Key) -> Source>) -> Self {
        Self { source_for, resolve_source_requests: vec![] }
    }

    pub async fn ensure_coverage(&self, requested: KeyTree, selection_handle: ExecutionHandle) -> Inferred { error("Unexpected coverage request".to_owned()) }

    pub async fn resolve_source(&self, path: MatPath, key: Key) -> Source {
        self.resolve_source_requests += Request::new(path, key);
        return source_for(path, key);
    }

    pub async fn subtree_at(&self, path: MatPath) -> KeyTree { error("Unexpected subtree request".to_owned()) }
}

#[derive(Debug, Clone, PartialEq)]
pub struct LedgerReaderTest_MockLedger_Request {
    pub path: MatPath,
    pub key: Key,
}

impl LedgerReaderTest_MockLedger_Request {
    pub fn new(path: MatPath, key: Key) -> Self {
        Self { path, key }
    }
}
