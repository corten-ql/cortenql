use apollo_compiler::ast::{Definition, Document, Type, Value};
use apollo_compiler::{name, Node};
use cortenql_errors::error::MessageError;

use crate::ast_node::{parse_document, AstNode};
use crate::extensions::is_parent_field;
use crate::parsed_selections::FragmentDefinitions;
use crate::tests::{schema, schema_with_defaults};
use crate::value_extensions::{collect_variable_references, collect_variable_references_following_fragments};
use crate::variable_usage_info_visitor::{
    collect_all_variable_usages, collect_variable_definitions, collect_variable_usages, combine_input_types,
};

/// The value of the argument of `{ field(arg: ...) }`.
pub(super) fn literal(text: &str) -> Node<Value> {
    let document = parse_document(&format!("{{ field(arg: {text}) }}")).unwrap();
    let operation = document.definitions[0].as_operation_definition().unwrap();
    operation.selection_set[0].as_field().unwrap().arguments[0].value.clone()
}

fn names(references: impl IntoIterator<Item = impl ToString>) -> Vec<String> {
    references.into_iter().map(|name| name.to_string()).collect()
}

#[test]
fn variable_references_of_nodes() {
    assert!(collect_variable_references(&literal("true")).is_empty());
    assert_eq!(names(collect_variable_references(&literal("$foo"))), ["foo"]);
    let cases: [(&str, &[&str]); 7] = [
        ("{__typename}", &[]),
        ("query Q($foo:Int) { __typename }", &[]),
        ("{x(foo:$foo)}", &["foo"]),
        ("{x(foo: $foo), y(bar: $bar)}", &["foo", "bar"]),
        ("{x @skip(if:$foo)}", &["foo"]),
        ("{x(arg:{a:{b:{c:$foo}}})}", &["foo"]),
        ("{x(arg:[[[$foo]]])}", &["foo"]),
    ];
    for (document, expected) in cases {
        assert_eq!(names(collect_variable_references(&parse_document(document).unwrap())), expected, "{document}");
    }
}

#[test]
fn variable_references_following_fragments_only_cover_the_node() {
    let document = parse_document(
        "{ a(x: $outside) b(y: $inside) { ...F } }
         fragment F on T { c(z: $spread) ...F }
         fragment G on T { d(w: $unreachable) }",
    )
    .unwrap();
    let fragments = FragmentDefinitions::of_document(&document);
    let b = &document.definitions[0].as_operation_definition().unwrap().selection_set[1];
    assert_eq!(names(collect_variable_references_following_fragments(b, &fragments)), ["inside", "spread"]);
    assert_eq!(names(collect_variable_references(b)), ["inside"]);
}

#[test]
fn all_children_of_a_document() {
    let document = parse_document("{ level1 { level2 { level3 } } }").unwrap();
    let children = AstNode::from(&document).all_children();
    assert_eq!(children.len(), 7);
    let fields: Vec<&str> = children
        .iter()
        .filter_map(|node| if let AstNode::Field(field) = node { Some(field.name.as_str()) } else { None })
        .collect();
    assert_eq!(fields, ["level1", "level2", "level3"]);
}

#[test]
fn is_parent_field_only_for_parent_fields() {
    let schema = schema_with_defaults(
        "extend type Query { foo: Foo } type Foo { bar: Bar } type Bar { parent: Foo @parent x: Int }",
    );
    let fields = &schema.get_object("Bar").unwrap().fields;
    assert!(is_parent_field(&fields["parent"]));
    assert!(!is_parent_field(&fields["x"]));
}

// ---- Variable usages ----

/// One usage per line: variable, type, context, and `=` if there is a default.
fn usages(sdl: &str, type_name: &str, document: &str) -> Vec<String> {
    let document = parse_document(document).unwrap();
    let fragments = FragmentDefinitions::of_document(&document);
    let all = collect_all_variable_usages(&document, &schema(sdl), type_name, &fragments).unwrap();
    let describe = |(name, usages): (_, &apollo_compiler::collections::IndexSet<_>)| {
        let describe = |usage: &crate::variable_usage_info_visitor::VariableUsageInfo| {
            let default = if usage.has_default_value { " =" } else { "" };
            format!("{name}: {}{default} in {}", usage.ty, usage.context_string)
        };
        usages.iter().map(describe).collect::<Vec<_>>()
    };
    all.iter().flat_map(describe).collect()
}

const INPUTS: &str = "
    input NestedInput { value: String! }
    input ContainerInput { nested: NestedInput! }
";

#[test]
fn variable_usages_in_field_arguments() {
    let cases: &[(&str, &str, &[&str])] = &[
        ("field(arg: String!): String", "{ field(arg: $var) }", &["var: String! in field 'field', argument 'arg'"]),
        ("field(arg: String!): String", r#"{ field(arg: "literal") }"#, &[]),
        (
            r#"field(arg: String = "default"): String"#,
            "{ field(arg: $var) }",
            &["var: String = in field 'field', argument 'arg'"],
        ),
        (
            r#"field(arg: [String!]! = ["default1"]): String"#,
            "{ field(arg: [$var1, $var2]) }",
            &["var1: String! in field 'field', argument 'arg'", "var2: String! in field 'field', argument 'arg'"],
        ),
        (
            "field1(arg: String!): String field2(arg: String!): String",
            "{ field1(arg: $var), field2(arg: $var), again: field1(arg: $var) }",
            &["var: String! in field 'field1', argument 'arg'", "var: String! in field 'field2', argument 'arg'"],
        ),
        (
            "field(arg: [[Int!]!]!): String",
            "{ field(arg: [[$var1], $var2]) }",
            &["var1: Int! in field 'field', argument 'arg'", "var2: [Int!]! in field 'field', argument 'arg'"],
        ),
    ];
    for (field, document, expected) in cases {
        assert_eq!(usages(&format!("type Query {{ {field} }}"), "Query", document), *expected, "{document}");
    }
}

#[test]
fn variable_usages_in_input_objects() {
    let sdl = format!(
        "{INPUTS}
         input UserInput {{ name: String!, age: Int = 3, tags: [String!]! }}
         input OneOfInput @oneOf {{ stringOption: String, intOption: Int }}
         type Query {{
           createUser(input: UserInput!): String
           process(input: OneOfInput!): String
           field(data: [[ContainerInput!]!]!): String
         }}"
    );
    let cases: &[(&str, &[&str])] = &[
        (
            "{ createUser(input: { name: $name, age: $age, tags: [$tag] }) }",
            &[
                "name: String! in input field 'UserInput.name'",
                "age: Int = in input field 'UserInput.age'",
                "tag: String! in input field 'UserInput.tags'",
            ],
        ),
        ("{ process(input: { stringOption: $var }) }", &["var: String in input field 'OneOfInput.stringOption'"]),
        (
            "{ field(data: [[$var1, { nested: { value: $var2 } }], [{ nested: $var3 }]]) }",
            &[
                "var1: ContainerInput! in field 'field', argument 'data'",
                "var2: String! in input field 'NestedInput.value'",
                "var3: NestedInput! in input field 'ContainerInput.nested'",
            ],
        ),
    ];
    for (document, expected) in cases {
        assert_eq!(usages(&sdl, "Query", document), *expected, "{document}");
    }
}

#[test]
fn variable_usages_in_directives() {
    let sdl = format!(
        r#"{INPUTS}
        directive @matrix(values: [[Int!]!]!) on FIELD
        directive @filter(values: [String!]! = ["default"]) on FIELD
        directive @complex(data: [[ContainerInput!]!]!) on FIELD
        type Query {{ field(arg: String): String }}"#
    );
    let cases: &[(&str, &[&str])] = &[
        (
            "{ field(arg: $fieldVar) @skip(if: $skipVar) }",
            &[
                "fieldVar: String in field 'field', argument 'arg'",
                "skipVar: Boolean! in directive 'skip', argument 'if'",
            ],
        ),
        (
            "{ field @matrix(values: [[$var1, 5], [$var3]]) }",
            &[
                "var1: Int! in directive 'matrix', argument 'values'",
                "var3: Int! in directive 'matrix', argument 'values'",
            ],
        ),
        (
            "{ a: field @filter(values: [$var1]) b: field @filter(values: $var2) }",
            &[
                "var1: String! in directive 'filter', argument 'values'",
                "var2: [String!]! = in directive 'filter', argument 'values'",
            ],
        ),
        (
            "{ field @complex(data: [[$var1, { nested: { value: $var2 } }]]) }",
            &[
                "var1: ContainerInput! in directive 'complex', argument 'data'",
                "var2: String! in input field 'NestedInput.value'",
            ],
        ),
    ];
    for (document, expected) in cases {
        assert_eq!(usages(&sdl, "Query", document), *expected, "{document}");
    }
}

#[test]
fn variable_usages_below_the_root() {
    let sdl = "
        type Query { foo: Foo search(query: String!): SearchResult }
        type Mutation { createUser(name: String!): String }
        type Foo { bar(filter: String): String, baz: String }
        type Post { title(filter: String): String }
        union SearchResult = Foo | Post
    ";
    let filter = "filter: String in field 'bar', argument 'filter'";
    let include = "include: Boolean! in directive 'include', argument 'if'";
    let cases: &[(&str, &str, &[&str])] = &[
        ("Mutation", "mutation { createUser(name: $name) }", &["name: String! in field 'createUser', argument 'name'"]),
        ("Foo", "fragment _ on Foo { bar(filter: $filter) }", &[filter]),
        (
            "Query",
            "{ foo { ...F } } fragment F on Foo { bar(filter: $filter) baz @include(if: $include) }",
            &[filter, include],
        ),
        ("Query", "{ foo { ...F @include(if: $include) } } fragment F on Foo { baz }", &[include]),
        (
            "Query",
            "{ search(query: $query) { ... on Foo { bar(filter: $filter) } ... on Post { title(filter: $title) } } }",
            &[
                "query: String! in field 'search', argument 'query'",
                filter,
                "title: String in field 'title', argument 'filter'",
            ],
        ),
    ];
    for (type_name, document, expected) in cases {
        assert_eq!(usages(sdl, type_name, document), *expected, "{document}");
    }
}

/// Not covered upstream: objects and lists where the schema has a scalar.
#[test]
fn variable_usages_in_json_literals() {
    let sdl = "scalar JSON type Query { field(arg: JSON, list: [JSON!]): String } directive @d(arg: JSON) on FIELD";
    assert_eq!(
        usages(sdl, "Query", "{ field(arg: { a: $a, b: [$b] }, list: [$c, { d: $d }]) }"),
        [
            "a: JSON in field 'field', argument 'arg'",
            "b: JSON in field 'field', argument 'arg'",
            "c: JSON! in field 'field', argument 'list'",
            "d: [JSON!] in field 'field', argument 'list'",
        ]
    );
    let document = parse_document("{ field @d(arg: { a: $a }) }").unwrap();
    assert!(collect_all_variable_usages(&document, &schema(sdl), "Query", &Default::default()).is_err());
}

#[test]
fn variable_usages_in_nested_selections() {
    let sdl = "
        type Query { foo(a: Int): Foo bar(a: Int): String nodes: [Node!]! either: Either }
        interface Node { id(a: Int): ID! }
        type Foo implements Node { id(a: Int): ID! sub(a: Int): String foo: Foo }
        type Baz implements Node { id(a: Int): ID! }
        union Either = Foo | Baz
    ";
    let cases: &[(&str, &[&str])] = &[
        // The arguments of a field come before what is below it, and its directives after that.
        ("{ foo(a: $a) @skip(if: $c) { sub(a: $b) } bar(a: $d) }", &["a", "b", "c", "d"]),
        ("{ ... on Query @skip(if: $b) { bar(a: $a) } ... { bar(a: $c) } }", &["a", "b", "c"]),
        // A fragment is followed once, also if it contains itself. The directives of each spread count.
        (
            "{ foo { ...F } ...Q @skip(if: $c) ...Q @skip(if: $d) }
             fragment F on Foo { sub(a: $a) ...F } fragment Q on Query { bar(a: $b) }",
            &["a", "b", "c", "d"],
        ),
        ("{ bar(a: $a) @skip(if: true) ... @include(if: false) { bar(a: $b) } }", &["a", "b"]),
        // The type of a fragment, an interface and a union.
        (
            "{ nodes { id(a: $a) ... on Foo { sub(a: $b) } } either { __typename ... on Baz { id(a: $c) } } }",
            &["a", "b", "c"],
        ),
        ("{ __schema { types { fields(includeDeprecated: $a) { name } } } }", &["a"]),
    ];
    for (document, expected) in cases {
        let names: Vec<_> = usages(sdl, "Query", document).iter().map(|usage| usage[..1].to_owned()).collect();
        assert_eq!(names, *expected, "{document}");
    }

    let schema = schema(sdl);
    for document in ["{ nope }", "{ ...Missing }", "{ bar { deeper } }", "{ ... on Nope { x } }"] {
        let document = parse_document(document).unwrap();
        assert!(collect_all_variable_usages(&document, &schema, "Query", &Default::default()).is_err(), "{document}");
    }
}

fn in_document<T>(text: &str, f: impl FnOnce(&Document, &FragmentDefinitions) -> T) -> T {
    let document = parse_document(text).unwrap();
    let fragments = FragmentDefinitions::of_document(&document);
    f(&document, &fragments)
}

#[test]
fn usages_of_one_variable_from_a_selection_set() {
    let schema = schema("type Query { f1(arg: String!): String f2(arg: Int!): String f3(arg: String!): String }");
    in_document("fragment _ on Query { f1(arg: $var1), f2(arg: $var2), f3(arg: $var1) }", |document, fragments| {
        let Definition::FragmentDefinition(fragment) = &document.definitions[0] else { panic!() };
        let usages = collect_variable_usages(&fragment.selection_set, &schema, "var1", "Query", fragments).unwrap();
        let contexts: Vec<&str> = usages.iter().map(|usage| usage.context_string.as_str()).collect();
        assert_eq!(contexts, ["field 'f1', argument 'arg'", "field 'f3', argument 'arg'"]);
        let unused = collect_variable_usages(document, &schema, "unused", "Query", fragments).unwrap();
        assert!(unused.is_empty());
        assert!(collect_variable_usages(document, &schema, "var1", "String", fragments).is_err());
    });
}

#[test]
fn variable_definitions_combine_usages() {
    let schema = schema(
        "type Query { f1(a: String): String f2(a: [Int!]): String f3(a: String): String f4(a: String!): String }",
    );
    in_document("{ f1(a: $var1), f2(a: $var2), f3(a: $var1), f4(a: $var1) }", |document, fragments| {
        let definitions = collect_variable_definitions(document, &schema, "Query", fragments).unwrap();
        let described: Vec<String> = definitions.iter().map(|d| format!("{}: {}", d.name, d.ty)).collect();
        assert_eq!(described, ["var1: String!", "var2: [Int!]"]);
    });
}

/// Not covered upstream: every type fits in a literal for a scalar, so it does not matter for the definition.
#[test]
fn variable_definitions_ignore_json_literals() {
    let schema = schema("scalar JSON type Query { f(id: ID!, json: JSON!, list: [JSON!]!): String }");
    in_document("{ f(id: $a, json: { a: $a, b: [$a, $b] }, list: [{ c: $c }]) }", |document, fragments| {
        let definitions = collect_variable_definitions(document, &schema, "Query", fragments).unwrap();
        let described: Vec<String> = definitions.iter().map(|d| format!("{}: {}", d.name, d.ty)).collect();
        assert_eq!(described, ["a: ID!", "b: JSON", "c: JSON"]);
    });
    in_document("{ f(id: $a, json: $a) }", |document, fragments| {
        assert!(collect_variable_definitions(document, &schema, "Query", fragments).is_err());
    });
}

#[test]
fn combines_input_types() {
    let parse = |text: &str| Type::parse(text, "type.graphql").unwrap();
    for (a, b, expected) in [
        ("String", "String!", "String!"),
        ("[String]", "[String!]", "[String!]"),
        ("[String]", "[String]!", "[String]!"),
        ("[[String]!]", "[[String!]]!", "[[String!]!]!"),
    ] {
        assert_eq!(combine_input_types(&parse(a), &parse(b)).unwrap(), parse(expected), "{a} {b}");
        assert_eq!(combine_input_types(&parse(b), &parse(a)).unwrap(), parse(expected), "{b} {a}");
    }
    let error = combine_input_types(&parse("[Int!]"), &Type::Named(name!("String"))).unwrap_err();
    assert!(error.is::<MessageError>());
}

/// The value of a variable is not put into a list, so the resolver of `list` would get a single ID.
#[test]
fn a_variable_is_not_for_a_list_and_a_single_value() {
    let schema = schema("type Query { one(id: ID!): String list(ids: [ID!]): String }");
    in_document("{ one(id: $id) list(ids: $id) }", |document, fragments| {
        let error = collect_variable_definitions(document, &schema, "Query", fragments).unwrap_err();
        assert!(error.to_string().contains("The uses of $id do not fit"), "{error}");
    });
    in_document("{ one(id: $id) list(ids: [$id]) }", |document, fragments| {
        assert!(collect_variable_definitions(document, &schema, "Query", fragments).is_ok());
    });
}
