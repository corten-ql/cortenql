//! Any JSON object fits the variables or is refused.
#![no_main]
use std::sync::LazyLock;

use apollo_compiler::ast::Document;
use libfuzzer_sys::fuzz_target;
use serde_json::{Map, Value};
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::values_resolver::coerce_variable_values;

static SCHEMA: LazyLock<GraphQLSchema> =
    LazyLock::new(|| GraphQLSchema::parse(include_str!("schema.graphqls"), "schema").expect("it is valid"));
static DOCUMENT: LazyLock<Document> = LazyLock::new(|| {
    let text = "query($a: Int $b: Float! = 1.5 $c: String $d: Boolean $e: ID $f: In $g: OneOf $h: [[E!]] $i: Long
        $j: Short $k: Byte $l: BigInteger $m: BigDecimal $n: Date $o: DateTime) { __typename }";
    Document::parse(text, "document").expect("it is valid")
});

fuzz_target!(|text: &str| {
    let Ok(given) = serde_json::from_str::<Map<String, Value>>(text) else { return };
    let operation = DOCUMENT.definitions[0].as_operation_definition().expect("it is one");
    let _ = coerce_variable_values(&SCHEMA, operation.variables.iter().map(|variable| &**variable), &given, None);
});
