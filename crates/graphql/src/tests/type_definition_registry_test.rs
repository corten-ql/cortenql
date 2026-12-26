use std::collections::BTreeSet;

use apollo_compiler::ast::{Definition, ObjectTypeDefinition};
use apollo_compiler::{name, Node};

use crate::graphql_schema::GraphQLSchema;
use crate::tests::registry;
use crate::type_definition_registry::TypeDefinitionRegistry;

fn type_names(registry: &TypeDefinitionRegistry) -> Vec<String> {
    registry.type_definitions().iter().map(|d| d.name().unwrap().to_string()).collect()
}

#[test]
fn an_empty_registry_knows_the_specification_scalars() {
    assert_eq!(type_names(&TypeDefinitionRegistry::new()), ["Int", "Float", "String", "Boolean", "ID"]);

    let round_tripped = registry(&TypeDefinitionRegistry::new().to_sdl());
    assert_eq!(type_names(&round_tripped).len(), 5);
    assert_eq!(round_tripped.directive_definitions().count(), 0);
    assert!(round_tripped.extension_definitions().is_empty());
}

#[test]
fn to_sdl_prints_an_object_without_fields() {
    let mut original = TypeDefinitionRegistry::new();
    let object = ObjectTypeDefinition {
        description: None,
        name: name!("Obj"),
        implements_interfaces: vec![],
        directives: Default::default(),
        fields: vec![],
    };
    original.add(Definition::ObjectTypeDefinition(Node::new(object))).unwrap();
    let parsed = registry(&original.to_sdl());
    assert!(parsed.get_type("Obj").unwrap().as_object_type_definition().unwrap().fields.is_empty());
}

const FULL_SDL: &str = r#"
    "@dir comment"
    directive @dir on INLINE_FRAGMENT
    "Scalar comment"
    scalar Scalar
    type Obj {
      "field comment"
      x: Int
    }
    input Inp { x: Int }
    union U = Obj
    enum E { A }
    interface I { x: Int }
    extend schema { mutation: Obj }
    extend scalar Scalar @specifiedBy(url: "")
    extend type Obj { y: Int }
    extend input Inp { y: Int }
    extend union U = Obj2
    type Obj2 { x: Int }
    extend enum E { B }
    extend interface I { y: Int }
"#;

#[test]
fn to_sdl_round_trips_a_full_schema() {
    let original = registry(FULL_SDL);
    let round_tripped = registry(&original.to_sdl());
    let definitions = |r: &TypeDefinitionRegistry| -> BTreeSet<String> {
        let directives = r.directive_definitions().cloned().map(Definition::DirectiveDefinition);
        let types = r.type_definitions().into_iter().cloned();
        directives.chain(types).chain(r.extension_definitions()).map(|d| d.to_string()).collect()
    };
    assert_eq!(definitions(&original), definitions(&round_tripped));
    assert_eq!(original.extension_definitions().len(), 7);
}

#[test]
fn to_sdl_filtered_applies_both_predicates() {
    let sdl = registry(FULL_SDL).to_sdl_filtered(|d| d.name().unwrap() != "I", |_| false);
    let filtered = registry(&sdl);
    assert!(filtered.get_type("I").is_none());
    assert!(filtered.get_type("Obj").is_some());
    assert_eq!(filtered.directive_definitions().count(), 0);
}

#[test]
fn types_come_before_scalars() {
    let names = type_names(&registry("scalar S type T { x: Int }"));
    assert_eq!(names, ["T", "Int", "Float", "String", "Boolean", "ID", "S"]);
}

#[test]
fn redefinitions_and_queries_are_rejected() {
    let error = |sdl: &str| TypeDefinitionRegistry::parse(sdl, "test").err().unwrap().to_string();
    let twice = "tried to redefine existing 'A' type at test:2:1, which is already defined at test:1:1";
    assert!(error("type A { x: Int }\ntype A { y: Int }").contains(twice));
    assert!(error("directive @d on OBJECT directive @d on OBJECT").contains("directive 'd'"));
    assert!(error("type Int { a: String }")
        .contains("Int is a scalar of GraphQL, so no other type can have this name at test:1:1"));
    assert!(error("extend enum String { A }").contains("String is a scalar of GraphQL"));
    assert!(error("query { x }").contains("non schema definition language (SDL) element at test:1:1"));
    assert!(!error("type A {").is_empty());
}

#[test]
fn a_file_can_have_only_comments() {
    for sdl in ["", " \n", "# a", "\u{FEFF}# a\r\n\n  # type A { x: Int }\n"] {
        assert!(TypeDefinitionRegistry::parse(sdl, "test").unwrap().get_type("A").is_none(), "{sdl:?}");
    }
    assert!(TypeDefinitionRegistry::parse("# a\ntype A { x: Int }", "test").unwrap().get_type("A").is_some());
}

#[test]
fn a_wrong_default_value_is_shown_as_it_is_in_the_schema() {
    for (ty, default) in [("Int", r#""a""#), ("[Int]", r#"[1, "a"]"#), ("I", "{b: 1}")] {
        let sdl = format!("type Query {{ a(x: {ty} = {default}): Int }}  input I {{ a: Int }}");
        let error = GraphQLSchema::parse(&sdl, "test").err().unwrap().to_string();
        let expected = format!("Invalid default value {default} for type {ty} of 'x' in 'Query.a' at test:1:16");
        assert!(error.contains(&expected), "{error}");
    }
}

#[test]
fn the_fields_of_a_one_of_input_can_all_be_left_out() {
    let parse =
        |fields: &str| GraphQLSchema::parse(&format!("type Query {{ a(x: I): Int }}\ninput I {fields}"), "test");
    for (fields, problem) in [
        ("@oneOf { a: Int! b: Int }", "'I.a' has to be nullable"),
        ("@oneOf { b: Int a: Int = 3 }", "'I.a' cannot have a default value"),
        ("@oneOf { b: Int a: Int! = 3 }", "'I.a' cannot have a default value"),
    ] {
        let error = parse(fields).err().unwrap().to_string();
        assert!(error.contains(problem) && error.contains(" at test:2:"), "{error}");
    }
    assert!(parse("@oneOf { a: [Int!] b: Int }").is_ok() && parse("{ a: Int! b: Int = 3 }").is_ok());
}

#[test]
fn a_default_value_that_leads_back_to_itself_is_refused() {
    let parse = |inputs: &str| GraphQLSchema::parse(&format!("type Query {{ a(x: A): Int }} {inputs}"), "test");
    for (inputs, fields) in [
        ("input A { a: A = {} }", "A.a, A.a"),
        ("input A { n: Int a: [A!] = [{n: 1}] }", "A.a, A.a"),
        ("input A { b: B = {} } input B { a: A = {b: {}} }", "B.a, B.a"),
        ("input A { b: B = {} } input B { c: C = {} } input C { b: [B] = {} }", "B.c, C.b, B.c"),
    ] {
        let error = parse(inputs).err().unwrap().to_string();
        assert!(error.contains(&format!("leads back to itself: {fields} at test:1:")), "{error}");
    }
    for inputs in [
        "input A { n: Int = 1 a: A }",
        "input A { a: A = null }",
        "input A { a: A = {a: null} }",
        "input A { a: [A] = [] }",
        "input A { b: B = {} c: B = {} } input B { a: A n: Int = 1 }",
    ] {
        assert!(parse(inputs).is_ok(), "{inputs}");
    }
}
