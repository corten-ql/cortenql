// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/AssertRoundTrip.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::invariants::check_viaduct_schema_invariants;
use crate::tests::utils_062e958d::BUILTIN_SCALARS;
use crate::tests::schema_diff::SchemaDiff;
use crate::tests::utils_062e958d::create_schema_with_source_locations;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 25
pub fn builtins() -> Inferred { BUILTIN_SCALARS }

// Kotlin line 28
pub fn check_round_trip(expected_schema: ViaductSchema, checker: FailureCollector) {
    check_viaduct_schema_invariants(expected_schema, checker);
    let tmp = ByteArrayOutputStream::new();
    expected_schema.to_binary_file(tmp);
    let bfile = ByteArrayInputStream::new(tmp.to_byte_array());
    let actual = ViaductSchema::from_binary_file(bfile, true);
    check_viaduct_schema_invariants(actual, checker);
    SchemaDiff::new(expected_schema, actual, checker)::diff();
}

// Kotlin line 49
pub fn assert_round_trip(expected_schema: ViaductSchema) {
    let checker = FailureCollector::new();
    check_round_trip(expected_schema, checker);
    checker.assert_empty("\n".to_owned());
}

// Kotlin line 60
pub fn assert_round_trip(sdl: String, extras: String) {
    let full_sdl = if extras.is_empty() { sdl } else { format!("{}\n{}", extras, sdl) };
    todo!("translate TryExpression at Kotlin line 72");
}

// Kotlin line 81
pub fn assert_round_trip(sdl_and_source_names: Vec<(String, String)>, sdl_with_no_location: Option<String>) {
    todo!("translate TryExpression at Kotlin line 91");
}
