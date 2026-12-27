use std::sync::{Arc, Mutex};

use super::{get, schema, schema_of_files};
use crate::schema::cortenql_schema::{Arg, CortenQLSchema, Definition, Field, TypeDef};
use crate::schema::validation::{validate, SchemaLocation, ValidationContext, ValidationRule};

type Log = Arc<Mutex<Vec<String>>>;
type Context<'s> = ValidationContext<'s>;

/// Writes down every call.
struct Recorder {
    name: &'static str,
    log: Log,
}
impl Recorder {
    fn add(&self, what: &str, name: &str) {
        self.log.lock().unwrap().push(format!("{}{what} {name}", self.name));
    }
}
impl ValidationRule for Recorder {
    fn visit_schema(&self, _: &mut Context<'_>) {
        self.add("schema", "");
    }
    fn visit_scalar<'s>(&self, _: &mut Context<'s>, def: TypeDef<'s>) {
        self.add("scalar", def.name());
    }
    fn visit_union<'s>(&self, _: &mut Context<'s>, def: TypeDef<'s>) {
        self.add("union", def.name());
    }
    fn visit_interface<'s>(&self, _: &mut Context<'s>, def: TypeDef<'s>) {
        self.add("interface", def.name());
    }
    fn visit_object<'s>(&self, _: &mut Context<'s>, def: TypeDef<'s>) {
        self.add("object", def.name());
    }
    fn visit_field<'s>(&self, _: &mut Context<'s>, field: Field<'s>) {
        self.add("field", &field.coordinate());
    }
    fn visit_field_arg<'s>(&self, _: &mut Context<'s>, field: Field<'s>, arg: Arg<'s>) {
        self.add("arg", &format!("{}.{}", field.coordinate(), arg.name()));
    }
}
fn calls(rules: &[&'static str], schema: &CortenQLSchema) -> Vec<String> {
    let log = Log::default();
    let rule = |name: &&'static str| Box::new(Recorder { name, log: log.clone() }) as Box<dyn ValidationRule>;
    assert!(validate(schema, &rules.iter().map(rule).collect::<Vec<_>>()).is_empty());
    let calls = log.lock().unwrap().clone();
    calls
}

#[test]
fn every_part_of_the_schema_is_visited() {
    let schema = schema(
        "scalar S  input In { text: S }  interface I { i: S }
         type Query implements I { i: S f(in: In): S }  union U = Query",
    );
    let visited = calls(&[""], &schema);
    for expected in [
        &["schema "][..],
        &["scalar S"],
        &["field In.text"],
        &["interface I", "field I.i"],
        &["object Query", "field Query.i", "field Query.f", "arg Query.f.in"],
        &["union U"],
    ] {
        assert!(visited.windows(expected.len()).any(|window| window == expected), "{expected:?} in {visited:#?}");
    }
}

#[test]
fn all_rules_look_at_a_part_before_the_next_part() {
    let schema = schema("type Query { a: Int }");
    let visited = calls(&["a ", "b "], &schema);
    let position = |call: &str| visited.iter().position(|it| it == call).unwrap();
    assert!(position("a schema ") < position("b schema "));
    assert!(position("b schema ") < position("a object Query"));
    assert!(position("b object Query") < position("a field Query.a"));
}

#[test]
fn locations_show_the_file_and_the_path() {
    let schema = schema_of_files(&[
        ("a.graphqls", "type Query { hello(arg: Int): String }"),
        ("b.graphqls", "extend type Query { other: Int }"),
    ]);
    let query = get(&schema, "Query");
    let hello = query.field("hello").unwrap();
    for (location, expected) in [
        (SchemaLocation::of_type(query), "a.graphqls:Query"),
        (SchemaLocation::of_field(hello), "a.graphqls:Query.hello"),
        (SchemaLocation::of_field(query.field("other").unwrap()), "b.graphqls:Query.other"),
        (SchemaLocation::of_field_arg(hello, hello.args().next().unwrap()), "a.graphqls:Query.hello.arg"),
        (SchemaLocation::new(&["Query", "hello"]), "Query.hello"),
        (SchemaLocation::of_type(query).in_file(None), "Query"),
    ] {
        assert_eq!(location.to_string(), expected);
    }
}
