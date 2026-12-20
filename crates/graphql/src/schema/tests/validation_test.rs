use std::sync::{Arc, Mutex};

use super::{get, schema, schema_of_files};
use crate::schema::cortenql_schema::{Arg, CortenQLSchema, Definition, Directive, EnumValue, Field, TypeDef};
use crate::schema::validation::{SchemaLocation, SchemaValidator, Severity, ValidationContext, ValidationRule};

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
    fn id(&self) -> &'static str {
        self.name
    }
    fn visit_schema(&self, _: &mut Context<'_>) {
        self.add("schema", "");
    }
    fn visit_directive<'s>(&self, _: &mut Context<'s>, directive: Directive<'s>) {
        self.add("directive", directive.name());
    }
    fn visit_directive_arg<'s>(&self, _: &mut Context<'s>, directive: Directive<'s>, arg: Arg<'s>) {
        self.add("directive arg", &format!("{}.{}", directive.name(), arg.name()));
    }
    fn visit_type_def<'s>(&self, _: &mut Context<'s>, def: TypeDef<'s>) {
        self.add("type", def.name());
    }
    fn visit_scalar<'s>(&self, _: &mut Context<'s>, def: TypeDef<'s>) {
        self.add("scalar", def.name());
    }
    fn visit_enum<'s>(&self, _: &mut Context<'s>, def: TypeDef<'s>) {
        self.add("enum", def.name());
    }
    fn visit_enum_value<'s>(&self, _: &mut Context<'s>, value: EnumValue<'s>) {
        self.add("value", value.name());
    }
    fn visit_union<'s>(&self, _: &mut Context<'s>, def: TypeDef<'s>) {
        self.add("union", def.name());
    }
    fn visit_input<'s>(&self, _: &mut Context<'s>, def: TypeDef<'s>) {
        self.add("input", def.name());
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
fn calls(phases: &[&[&'static str]], schema: &CortenQLSchema) -> Vec<String> {
    let log = Log::default();
    let rule = |name: &&'static str| Box::new(Recorder { name, log: log.clone() }) as Box<dyn ValidationRule>;
    let validator = SchemaValidator::new(phases.iter().map(|rules| rules.iter().map(rule).collect()).collect());
    assert!(validator.validate(schema).is_empty());
    let calls = log.lock().unwrap().clone();
    calls
}

#[test]
fn every_part_of_the_schema_is_visited() {
    let schema = schema(
        "directive @auth(role: S) on OBJECT  scalar S  enum E { A B }  input In { text: S }  interface I { i: S }
         type Query implements I { i: S f(in: In): S }  union U = Query",
    );
    let visited = calls(&[&[""]], &schema);
    for expected in [
        &["schema ", "directive auth", "directive arg auth.role"][..],
        &["type S", "scalar S"],
        &["type E", "enum E", "value A", "value B"],
        &["type In", "input In", "field In.text"],
        &["type I", "interface I", "field I.i"],
        &["type Query", "object Query", "field Query.i", "field Query.f", "arg Query.f.in"],
        &["type U", "union U"],
    ] {
        assert!(visited.windows(expected.len()).any(|window| window == expected), "{expected:?} in {visited:#?}");
    }
}

#[test]
fn rules_of_a_phase_go_together_and_phases_after_each_other() {
    let schema = schema("type Query { a: Int }");
    let visited = calls(&[&["a ", "b "], &["c "]], &schema);
    let position = |call: &str| visited.iter().position(|it| it == call).unwrap();
    assert!(position("a schema ") < position("b schema "));
    assert!(position("b schema ") < position("a object Query"));
    assert!(position("b field Query.a") < position("c schema "));
}

struct TwoErrors;
impl ValidationRule for TwoErrors {
    fn id(&self) -> &'static str {
        "two-errors"
    }
    fn visit_schema(&self, context: &mut Context<'_>) {
        context.report_error("ERROR_1", "First error", SchemaLocation::new(&["Query"]));
        context.report("ERROR_2", "Second error", SchemaLocation::new(&["Query"]), Severity::Warning);
    }
}

#[test]
fn errors_are_collected_from_all_phases() {
    let schema = schema("type Query { a: Int }");
    assert!(SchemaValidator::new(vec![]).validate(&schema).is_empty());
    let validator = SchemaValidator::new(vec![vec![Box::new(TwoErrors)], vec![Box::new(TwoErrors)]]);
    let errors = validator.validate(&schema);
    let found: Vec<_> = errors.iter().map(|it| (it.code, it.severity)).collect();
    let both = [("ERROR_1", Severity::Error), ("ERROR_2", Severity::Warning)];
    assert_eq!(found, [both, both].concat());
    assert_eq!(validator.rules().map(|rule| rule.id()).collect::<Vec<_>>(), ["two-errors"; 2]);

    let mut context = ValidationContext::new(&schema);
    context.report_error("EARLIER", "Earlier error", SchemaLocation::new(&["Query"]));
    context.walk_schema(&[Box::new(TwoErrors)]);
    let codes: Vec<_> = context.errors().iter().map(|it| it.code).collect();
    assert_eq!(codes, ["EARLIER", "ERROR_1", "ERROR_2"]);
}

#[test]
fn locations_show_the_file_and_the_path() {
    let schema = schema_of_files(&[
        ("a.graphqls", "type Query { hello(arg: Int): String }  directive @d on OBJECT"),
        ("b.graphqls", "extend type Query { other: Int }"),
    ]);
    let query = get(&schema, "Query");
    let hello = query.field("hello").unwrap();
    for (location, expected) in [
        (SchemaLocation::of_type(query), "a.graphqls:Query"),
        (SchemaLocation::of_field(hello), "a.graphqls:Query.hello"),
        (SchemaLocation::of_field(query.field("other").unwrap()), "b.graphqls:Query.other"),
        (SchemaLocation::of_field_arg(hello, hello.args().next().unwrap()), "a.graphqls:Query.hello.arg"),
        (SchemaLocation::of_directive(schema.get_directive("d").unwrap()), "a.graphqls:@d"),
        (SchemaLocation::new(&["Query", "hello"]), "Query.hello"),
        (SchemaLocation::of_type(query).in_file(None), "Query"),
    ] {
        assert_eq!(location.to_string(), expected);
    }
}
