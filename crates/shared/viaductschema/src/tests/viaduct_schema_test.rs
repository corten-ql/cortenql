use super::{get, names, schema, try_schema};
use crate::literal::Literal;
use crate::viaduct_schema::{Arg, Definition, Field, TypeDefKind, ViaductSchema, VIADUCT_IGNORE_SYMBOL};

fn field<'s>(schema: &'s ViaductSchema, coordinate: &str) -> Field<'s> {
    let (def, name) = coordinate.split_once('.').unwrap();
    get(schema, def).field(name).unwrap_or_else(|| panic!("no field {coordinate}"))
}
fn arg<'s>(schema: &'s ViaductSchema, coordinate: &str) -> Arg<'s> {
    let (parent, name) = coordinate.rsplit_once('.').unwrap();
    field(schema, parent).args().find(|arg| arg.name() == name).unwrap()
}
fn directives<'s>(def: impl Definition<'s>) -> Vec<&'s str> {
    def.applied_directives().into_iter().map(|applied| applied.name.as_str()).collect()
}

const ALL_KINDS: &str = "
    type Query implements A { foo(a: Int): String a: Int }  enum E { V }  input I { a: Int }
    interface A { a(b: [String]): Int }  scalar S  union U = Query";

#[test]
fn kinds_have_input_and_output_roles() {
    let schema = schema(ALL_KINDS);
    use TypeDefKind::*;
    for (name, kind, is_simple, is_composite, is_output, is_record) in [
        ("S", Scalar, true, false, true, false),
        ("E", Enum, true, false, true, false),
        ("I", Input, false, false, false, true),
        ("Query", Object, false, true, true, true),
        ("A", Interface, false, true, true, true),
        ("U", Union, false, true, true, false),
    ] {
        assert_eq!(get(&schema, name).kind(), kind, "{name}");
        let actual = (kind.is_simple(), kind.is_composite(), kind.is_output(), kind.is_record());
        assert_eq!(actual, (is_simple, is_composite, is_output, is_record), "{name}");
        assert_eq!(kind.is_output_record(), matches!(kind, Object | Interface), "{name}");
    }
}

#[test]
fn definitions_belong_to_their_schema_and_type() {
    let schema = schema(ALL_KINDS);
    assert!(schema.types().all(|def| def.schema().is_same(&schema)));
    assert!(schema.directives().all(|directive| directive.schema().is_same(&schema)));
    for def in schema.types() {
        for field in def.fields() {
            assert_eq!(field.containing_def(), def);
            assert_eq!(field.containing_extension().def(), def);
            assert_eq!(def.field(field.name()), Some(field));
        }
    }
    assert_ne!(field(&schema, "Query.a"), field(&schema, "A.a"));
}

#[test]
fn descriptions_for_messages_name_the_kind_and_type() {
    let schema = schema(ALL_KINDS);
    let check = |actual: String, expected: &[&str]| {
        assert!(expected.iter().all(|part| actual.contains(part)), "{actual}");
    };
    for (name, kind) in
        [("Query", "Object"), ("E", "Enum"), ("I", "Input"), ("A", "Interface"), ("S", "Scalar"), ("U", "Union")]
    {
        check(get(&schema, name).describe(), &[name, kind]);
    }
    check(field(&schema, "Query.foo").describe(), &["foo", "Field", "String"]);
    check(field(&schema, "I.a").describe(), &["a", "Field", "Int"]);
    check(arg(&schema, "Query.foo.a").describe(), &["a", "Arg", "Int"]);
    check(arg(&schema, "A.a.b").describe(), &["b", "Arg", "String"]);
    check(get(&schema, "E").enum_value("V").unwrap().describe(), &["V", "EnumValue"]);
}

#[test]
fn only_inputs_have_effective_defaults() {
    let schema = schema(
        "type Query { out: String foo(a: String, b: Int! = 1, c: String!, d: String = null): String }
         interface F { out: String }
         input I { a: String b: Int! = 1 c: String! }",
    );
    assert_eq!(field(&schema, "Query.out").effective_default_value(), None);
    assert_eq!(field(&schema, "F.out").effective_default_value(), None);
    let show = |value: Option<&Literal>| value.map(Literal::to_string);
    for (name, given, effective) in [
        ("a", None, Some("null")),
        ("b", Some("1"), Some("1")),
        ("c", None, None),
        ("d", Some("null"), Some("null")),
    ] {
        let arg = arg(&schema, &format!("Query.foo.{name}"));
        assert_eq!(show(arg.default_value()).as_deref(), given, "{name}");
        assert_eq!(show(arg.effective_default_value()).as_deref(), effective, "{name}");
        if let Some(field) = get(&schema, "I").field(name) {
            assert_eq!(show(field.default_value()).as_deref(), given, "{name}");
            assert_eq!(show(field.effective_default_value()).as_deref(), effective, "{name}");
        }
    }
}

#[test]
fn fields_are_found_by_path() {
    let schema = schema("type Query { a: A }  interface A { b: B }  interface B { c: C }  type C { d: String }");
    let query = get(&schema, "Query");
    for (path, coordinate) in [(&["a", "b"][..], "A.b"), (&["a", "b", "c"], "B.c"), (&["a", "b", "c", "d"], "C.d")] {
        assert_eq!(query.field_at(path).unwrap(), field(&schema, coordinate));
        assert_eq!(query.field_at(path).unwrap().coordinate(), coordinate);
    }
    for (path, expected) in [
        (&[][..], "at least one member"),
        (&["foo"], "Missing path segment ([foo] @ 0)"),
        (&["a", "foo"], "Missing path segment ([a, foo] @ 1)"),
        (&["a", "b", "c", "d", "e"], "Non-record path segment ([a, b, c, d, e] @ 3)"),
    ] {
        let message = query.field_at(path).unwrap_err().to_string();
        assert!(message.contains(expected), "{message}");
    }
}

#[test]
fn a_field_never_has_args_if_no_implementation_adds_some() {
    let schema = schema(
        "input Filter { value: String }
         type Query implements B & A { plain: String objectArgs(arg: Int = 1): String interfaceArgs: String }
         interface B implements A { plain: String objectArgs: String interfaceArgs: String }
         interface Unused implements A { plain: String objectArgs: String interfaceArgs(arg: Int): String }
         type Plain implements A { plain: String objectArgs: String interfaceArgs: String }
         interface A { plain: String }
         extend interface A { objectArgs: String interfaceArgs: String }
         interface C { x: String }
         type Late { y: Int }
         extend type Late implements C { x(arg: Int!): String }",
    );
    for (coordinate, expected) in [
        ("Filter.value", true),
        ("A.plain", true),
        ("B.plain", true),
        ("Query.plain", true),
        ("A.objectArgs", false),
        ("B.objectArgs", false),
        ("Query.objectArgs", false),
        ("Plain.objectArgs", true),
        ("Unused.objectArgs", true),
        ("A.interfaceArgs", false),
        ("Unused.interfaceArgs", false),
        ("B.interfaceArgs", true),
        ("Query.interfaceArgs", true),
        ("Plain.interfaceArgs", true),
        ("C.x", false),
    ] {
        assert_eq!(field(&schema, coordinate).never_has_args(), expected, "{coordinate}");
    }
}

#[test]
fn fields_of_interfaces_are_overridden() {
    let schema = schema(
        "type Query { foo: String }  interface A { a: String }  interface B implements A { a: String! b: String }
         interface C implements A & B { a: String! b: String c: Int }",
    );
    let overrides = ["A.a", "B.a", "B.b", "C.a", "C.b", "C.c"].map(|it| field(&schema, it).is_override());
    assert_eq!(overrides, [false, true, false, true, true, false]);
}

#[test]
fn extensions_keep_their_members_and_directives() {
    let directive = "directive @tag(name: String!) repeatable on
        OBJECT | INTERFACE | ENUM | INPUT_OBJECT | UNION | SCALAR";
    for (keyword, body) in [
        ("enum", "{ M1 }"),
        ("type", "{ M1: String }"),
        ("interface", "{ M1: String }"),
        ("input", "{ M1: String }"),
        ("union", "= M1"),
    ] {
        let part = |i: usize| format!("{keyword} X @tag(name: \"part{i}\") {}", body.replace('1', &i.to_string()));
        let schema = schema(&format!(
            "{directive} type M1 {{ a: Int }} type M2 {{ a: Int }} type M3 {{ a: Int }}
             {} extend {} extend {} extend {keyword} X @tag(name: \"last\")",
            part(1),
            part(2),
            part(3)
        ));
        let def = get(&schema, "X");
        let parts: Vec<_> = def
            .extensions()
            .map(|it| (it.is_base(), it.member_names(), it.applied_directives()[0].arguments["name"].to_string()))
            .collect();
        let expected = [
            (true, vec!["M1"], "\"part1\"".to_owned()),
            (false, vec!["M2"], "\"part2\"".to_owned()),
            (false, vec!["M3"], "\"part3\"".to_owned()),
            (false, vec![], "\"last\"".to_owned()),
        ];
        assert_eq!(parts, expected, "{keyword}");
        assert_eq!(directives(def), ["tag"; 4], "{keyword}");
        assert_eq!(def.base(), def.extensions().next().unwrap());
        for field in def.fields() {
            assert!(field.containing_extension().member_names().contains(&field.name()));
        }
        for value in def.enum_values() {
            assert!(value.containing_extension().member_names().contains(&value.name()));
        }
    }
}

#[test]
fn applied_directives_are_listed_in_order() {
    let schema = schema(
        "directive @d1 on OBJECT | FIELD_DEFINITION | ENUM_VALUE | ARGUMENT_DEFINITION | SCALAR | INPUT_FIELD_DEFINITION
         directive @d2 on OBJECT | FIELD_DEFINITION | ENUM_VALUE | ARGUMENT_DEFINITION | SCALAR | INPUT_FIELD_DEFINITION
         directive @meta(info: String! @d1) on ARGUMENT_DEFINITION
         directive @checked(min: Int @meta(info: \"test\")) on FIELD_DEFINITION
         scalar S @d1  extend scalar S @d2
         type Query @d2 { f(a: Int @d1 @d2): String @d2 @d1  g: Int @checked(min: 0) }  extend type Query @d1
         enum E { V1 @d1 @d2 V2 }
         input I @oneOf { a: Int @d2 }",
    );
    assert_eq!(directives(get(&schema, "S")), ["d1", "d2"]);
    assert_eq!(directives(get(&schema, "Query")), ["d2", "d1"]);
    assert_eq!(directives(field(&schema, "Query.f")), ["d2", "d1"]);
    assert_eq!(directives(arg(&schema, "Query.f.a")), ["d1", "d2"]);
    assert_eq!(directives(get(&schema, "E").enum_value("V1").unwrap()), ["d1", "d2"]);
    assert!(directives(get(&schema, "E").enum_value("V2").unwrap()).is_empty());
    assert_eq!(directives(field(&schema, "I.a")), ["d2"]);
    assert!(get(&schema, "I").has_applied_directive("oneOf"));
    assert!(!get(&schema, "I").has_applied_directive("d1"));
    let min = schema.get_directive("checked").unwrap().args().next().unwrap();
    assert_eq!(min.applied_directive("meta").unwrap().to_string(), "@meta(info: \"test\")");
}

#[test]
fn applied_directives_have_a_value_for_every_argument() {
    let schema = schema(
        "directive @d(none: String, some: String = \"x\", nothing: String = null, must: Int! = 1, in: I) on OBJECT
         input I { a: String = \"inner\" }
         type Query @d { a: Int }
         type T @d(must: 2, some: null, in: {}) { a: Int }",
    );
    let shown = |name| get(&schema, name).applied_directives()[0].to_string();
    assert_eq!(shown("Query"), "@d(in: null, must: 1, none: null, nothing: null, some: \"x\")");
    assert_eq!(shown("T"), "@d(in: {}, must: 2, none: null, nothing: null, some: null)");
}

#[test]
fn objects_know_their_interfaces_and_unions() {
    let schema = schema(
        "interface Node { id: ID! }  interface Sub implements Node { id: ID! }
         type A implements Sub & Node { id: ID! }  type B { id: ID! }  extend type B implements Node
         union U = A  extend union U = B  union V = A  type Query { a: Int }",
    );
    assert_eq!(names(get(&schema, "Node").possible_object_types()), ["A", "B"]);
    assert_eq!(names(get(&schema, "Sub").possible_object_types()), ["A"]);
    assert_eq!(names(get(&schema, "U").possible_object_types()), ["A", "B"]);
    assert_eq!(names(get(&schema, "A").possible_object_types()), ["A"]);
    assert!(get(&schema, "Int").possible_object_types().is_empty());
    assert_eq!(names(get(&schema, "A").unions()), ["U", "V"]);
    assert_eq!(names(get(&schema, "A").supers()), ["Sub", "Node"]);
    let nodes: Vec<_> = schema.types().filter(|def| def.is_node()).collect();
    let mut nodes = names(nodes);
    nodes.sort_unstable();
    assert_eq!(nodes, ["A", "B", "Node", "Sub"]);
}

#[test]
fn descriptions_are_kept() {
    let quotes = "\"\"\"";
    let schema = schema(&format!(
        "{quotes}First line\nSecond line{quotes} type Query {{ \"A field\" foo(\"An arg\" a: Int): String bar: Int }}
         enum Status {{ \"Active status\" ACTIVE INACTIVE }}"
    ));
    assert_eq!(get(&schema, "Query").description(), Some("First line\nSecond line"));
    assert_eq!(get(&schema, "Status").description(), None);
    assert_eq!(field(&schema, "Query.foo").description(), Some("A field"));
    assert_eq!(field(&schema, "Query.bar").description(), None);
    assert_eq!(arg(&schema, "Query.foo.a").description(), Some("An arg"));
    assert_eq!(get(&schema, "Status").enum_value("ACTIVE").unwrap().description(), Some("Active status"));
    assert_eq!(get(&schema, "Status").enum_value("INACTIVE").unwrap().description(), None);
}

const ROOTS: &str = "type Query { a: Int }  type Mutation { a: Int }  type Subscription { a: Int }
    type Foo { a: Int }  type Bar { a: Int }  type Baz { a: Int }";

#[test]
fn root_types_come_from_the_schema_definition_or_their_usual_names() {
    for (definition, expected, is_custom) in [
        ("", ["Query", "Mutation", "Subscription"], false),
        ("schema { query: Foo }", ["Foo", "Mutation", "Subscription"], true),
        ("schema { query: Foo mutation: Bar subscription: Baz }", ["Foo", "Bar", "Baz"], true),
        (
            "schema { query: Query mutation: Mutation subscription: Subscription }",
            ["Query", "Mutation", "Subscription"],
            false,
        ),
    ] {
        let schema = schema(&format!("{definition} {ROOTS}"));
        let roots = [schema.query_type(), schema.mutation_type(), schema.subscription_type()];
        assert_eq!(roots.map(|it| it.unwrap().name()), expected, "{definition}");
        assert_eq!(schema.has_custom_schema(), is_custom, "{definition}");
    }
    let without = schema("type Foo { a: Int }");
    assert_eq!([without.query_type(), without.mutation_type(), without.subscription_type()], [None; 3]);
}

#[test]
fn names_have_to_refer_to_something_suitable() {
    for sdl in [
        "schema { query: Foo }  type Bar { a: Int }",
        "schema { query: Foo }  interface Foo { a: Int }",
        "type Query { a: Missing }",
        "type Query { a(b: Missing): Int }",
        "type Query implements Missing { a: Int }",
        "type Query implements Other { a: Int }  type Other { a: Int }",
        "union U = Missing",
        "union U = I  interface I { a: Int }",
        "type Query @missing { a: Int }",
        "directive @d(a: Int!) on OBJECT  type Query @d { a: Int }",
    ] {
        assert!(try_schema(sdl).is_err(), "{sdl}");
    }
}

#[test]
fn the_empty_schema_has_nothing() {
    let schema = ViaductSchema::empty();
    assert_eq!((schema.types().count(), schema.directives().count()), (0, 0));
    assert!(schema.query_type().is_none());
}

#[test]
fn placeholders_are_left_out() {
    let ignored = VIADUCT_IGNORE_SYMBOL;
    let schema = schema(&format!(
        "type {ignored} {{ a: Int }}  type Query {{ {ignored}: Int a: Int }}  union U = {ignored} | Query"
    ));
    assert!(schema.get_type(ignored).is_none());
    assert_eq!(names(get(&schema, "Query").fields()), ["a"]);
    assert_eq!(names(get(&schema, "U").possible_object_types()), ["Query"]);
}

#[test]
fn a_node_may_implement_node_indirectly() {
    let schema = schema(
        "interface Node { id: ID! }  interface Sub implements Node { id: ID! }  interface Other { id: ID! }
         type A implements Sub { id: ID! }  type B implements Other { id: ID! }",
    );
    assert_eq!(["A", "B", "Sub", "Other"].map(|name| get(&schema, name).is_node()), [true, false, true, false]);
}

#[test]
fn the_locations_of_a_directive_are_listed_once() {
    let schema = schema("directive @d on OBJECT | ENUM | OBJECT");
    assert_eq!(schema.get_directive("d").unwrap().allowed_locations().len(), 2);
}
