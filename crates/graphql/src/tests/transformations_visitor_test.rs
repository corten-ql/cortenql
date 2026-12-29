use apollo_compiler::ast::Definition;
use apollo_compiler::Name;

use crate::graphql_schema::{get_children_for_type, GraphQLSchema, SchemaChild};
use crate::scope_directive_parser::members;
use crate::scope_filter::{all_members, VisibleSchema};
use crate::tests::{interfaces, member_names, names, schema};
use crate::transformations_visitor::transform_schema;

/// Replaces the members of each type with whatever the function returns.
fn transform(schema: &GraphQLSchema, f: impl Fn(&Name, Vec<SchemaChild>) -> Vec<SchemaChild>) -> GraphQLSchema {
    let members = all_members(schema).into_iter();
    let visible = VisibleSchema::new(members.map(|(name, members)| (name.clone(), f(&name, members))).collect());
    transform_schema(schema, &visible).unwrap()
}

fn without(children: Vec<SchemaChild>, name: &str) -> Vec<SchemaChild> {
    children.into_iter().filter(|c| c.name() != name).collect()
}

fn declared(definition: &Definition) -> Vec<String> {
    names(&members(definition))
}

/// Adds the last member of `donor` to `add`, and removes the member with that name from `remove`.
fn check_add_and_remove(sdl: &str, add: &str, remove: &str, member: &str) {
    let source = schema(&format!("type Query {{ unused: String }} {sdl}"));
    let donated = get_children_for_type(&source.types[remove]).unwrap().pop().unwrap();
    assert_eq!(donated.name(), member);
    let transformed = transform(&source, |name, mut children| {
        if name == add {
            children.push(donated.clone());
            children
        } else if name == remove {
            without(children, member)
        } else {
            children
        }
    });
    let (first, both) = (member_names(&source, add), member_names(&source, remove));
    assert_eq!(member_names(&transformed, add), both);
    assert_eq!(declared(transformed.registry().get_type(add).unwrap()), both);
    assert_eq!(member_names(&transformed, remove), first);
    assert_eq!(declared(transformed.registry().get_type(remove).unwrap()), first);
}

#[test]
fn object_type_fields() {
    check_add_and_remove("type Add { one: String } type Remove { one: String two: String }", "Add", "Remove", "two");
}

#[test]
fn interface_type_fields() {
    let sdl = "interface Add { one: String } interface Remove { one: String two: String }";
    check_add_and_remove(sdl, "Add", "Remove", "two");
}

#[test]
fn input_type_fields() {
    check_add_and_remove("input Add { one: String } input Remove { one: String two: String }", "Add", "Remove", "two");
}

#[test]
fn enum_values() {
    check_add_and_remove("enum Add { ONE } enum Remove { ONE TWO }", "Add", "Remove", "TWO");
}

#[test]
fn union_members() {
    let sdl = "union Add = ONE union Remove = ONE | TWO type ONE { one: String } type TWO { two: String }";
    check_add_and_remove(sdl, "Add", "Remove", "TWO");
}

#[test]
fn preserves_extension_ownership_and_directives_for_every_supported_type_kind() {
    let source = schema(
        r#"
        directive @metadata(label: String!) repeatable on OBJECT | INTERFACE | INPUT_OBJECT | ENUM | UNION
        schema { query: RootQuery }
        type RootQuery { value: ExtendedObject }

        interface ObjectContract { extensionObject: String }
        type ExtendedObject { baseObject: String }
        extend type ExtendedObject implements ObjectContract @metadata(label: "object") {
          extensionObject: String
          removeObject: String
        }

        interface ParentInterface { parent: String }
        interface ExtendedInterface { baseInterface: String }
        extend interface ExtendedInterface implements ParentInterface @metadata(label: "interface") {
          parent: String
          extensionInterface: String
          removeInterface: String
        }

        input ExtendedInput { baseInput: String }
        extend input ExtendedInput @metadata(label: "input") {
          extensionInput: String
          removeInput: String
        }

        enum ExtendedEnum { BASE_ENUM }
        extend enum ExtendedEnum @metadata(label: "enum") { EXTENSION_ENUM REMOVE_ENUM }

        type BaseMember { value: String }
        type ExtensionMember { value: String }
        type RemoveMember { value: String }
        union ExtendedUnion = BaseMember
        extend union ExtendedUnion @metadata(label: "union") = ExtensionMember | RemoveMember
        "#,
    );
    let transformed = transform(&source, |name, children| match name.as_str() {
        "ExtendedObject" => without(children, "removeObject"),
        "ExtendedInterface" => without(children, "removeInterface"),
        "ExtendedInput" => without(children, "removeInput"),
        "ExtendedEnum" => without(children, "REMOVE_ENUM"),
        "ExtendedUnion" => without(children, "RemoveMember"),
        _ => children,
    });
    let round_tripped = schema(&transformed.registry().to_sdl());

    let expected: [(&str, &str, &[&str]); 5] = [
        ("ExtendedObject", "baseObject", &["extensionObject", "ObjectContract"]),
        ("ExtendedInterface", "baseInterface", &["parent", "extensionInterface", "ParentInterface"]),
        ("ExtendedInput", "baseInput", &["extensionInput"]),
        ("ExtendedEnum", "BASE_ENUM", &["EXTENSION_ENUM"]),
        ("ExtendedUnion", "BaseMember", &["ExtensionMember"]),
    ];
    for (name, base, extension) in expected {
        let registry = transformed.registry();
        assert_eq!(declared(registry.get_type(name).unwrap()), [base]);
        let [only] = registry.type_extensions(name) else { panic!("{name} has one extension") };
        assert_eq!(declared(only), extension);
        assert!(only.directives().has("metadata"));

        assert_eq!(member_names(&round_tripped, name), [&[base], extension].concat());
        assert!(round_tripped.types[name].directives().has("metadata"));
    }
}

#[test]
fn keeps_directive_only_extensions_and_drops_empty_ones() {
    let source = schema(
        "
        directive @metadata on OBJECT
        type Query { value: DirectiveOnlyExtension }
        type DirectiveOnlyExtension { base: String }
        extend type DirectiveOnlyExtension @metadata { remove: String }
        type EmptyExtension { base: String }
        extend type EmptyExtension { remove: String }
        ",
    );
    let transformed = transform(&source, |_, children| without(children, "remove"));

    let [directive_only] = transformed.registry().type_extensions("DirectiveOnlyExtension") else { panic!() };
    assert!(declared(directive_only).is_empty());
    assert!(directive_only.directives().has("metadata"));
    assert!(transformed.registry().type_extensions("EmptyExtension").is_empty());

    let round_tripped = schema(&transformed.registry().to_sdl());
    assert!(round_tripped.types["DirectiveOnlyExtension"].directives().has("metadata"));
    assert_eq!(member_names(&round_tripped, "DirectiveOnlyExtension"), ["base"]);
    assert_eq!(member_names(&round_tripped, "EmptyExtension"), ["base"]);
}

// ---- Type removal ----

/// Empties the types whose only field is `_`, then removes whatever that makes useless.
fn prune(sdl: &str) -> GraphQLSchema {
    transform(&schema(sdl), |_, children| {
        let is_placeholder = |c: &SchemaChild| match c {
            SchemaChild::Field(_) | SchemaChild::InputField(_) => c.name() == "_",
            _ => false,
        };
        if !children.is_empty() && children.iter().all(is_placeholder) {
            Vec::new()
        } else {
            children
        }
    })
}

#[test]
fn prunes_empty_object_types() {
    let pruned = prune(
        "
        type Query { one: Foo two: Bar three: Baz }
        type Foo { one: String }
        type Bar { one: String }
        type Baz { _: String }
        ",
    );
    assert_eq!(member_names(&pruned, "Query"), ["one", "two"]);
    assert!(!pruned.types.contains_key("Baz"));
}

#[test]
fn prunes_empty_input_object_types() {
    let pruned = prune(
        "
        type Query { one(foo: Foo): Int two(bar: Bar, baz: Baz): String }
        input Foo { one: String }
        input Bar { one: String baz: Baz }
        input Baz { _: String }
        ",
    );
    assert_eq!(member_names(&pruned, "Query"), ["one", "two"]);
    assert_eq!(member_names(&pruned, "Bar"), ["one"]);
    assert!(!pruned.types.contains_key("Baz"));
    let arguments = &pruned.get_object("Query").unwrap().fields["two"].arguments;
    assert_eq!(arguments.iter().map(|a| a.name.as_str()).collect::<Vec<_>>(), ["bar"]);
}

#[test]
fn prunes_transitive_empty_object_types() {
    let pruned = prune(
        "
        type Query { one: Foo two: Bar three: Baz! }
        type Foo { one: String }
        type Bar { one: String }
        type Baz { one: Bim }
        type Bim { one: Boop! two: Bim }
        type Boop { _: String }
        ",
    );
    assert_eq!(member_names(&pruned, "Query"), ["one", "two"]);
    for removed in ["Baz", "Bim", "Boop"] {
        assert!(!pruned.types.contains_key(removed), "{removed}");
    }
}

#[test]
fn prunes_empty_interface_types() {
    let pruned = prune(
        "
        type Query { a: Foo b: Bar }
        interface OneInterface { one: String }
        interface TwoInterface { _: String }
        type Foo implements OneInterface { one: String }
        type Bar implements OneInterface & TwoInterface { _: String one: String two: String }
        ",
    );
    assert_eq!(member_names(&pruned, "Query"), ["a", "b"]);
    assert_eq!(interfaces(&pruned, "Foo"), ["OneInterface"]);
    assert_eq!(interfaces(&pruned, "Bar"), ["OneInterface"]);
    assert!(!pruned.types.contains_key("TwoInterface"));
}

#[test]
fn prunes_union_types() {
    let pruned = prune(
        "
        type Query { one: UnionOne two: UnionTwo }
        union UnionOne = Baz
        union UnionTwo = Foo | Bar | Baz
        type Foo { one: String }
        type Bar { one: String }
        type Baz { _: String }
        ",
    );
    assert_eq!(member_names(&pruned, "Query"), ["two"]);
    assert_eq!(member_names(&pruned, "UnionTwo"), ["Foo", "Bar"]);
    assert!(!pruned.types.contains_key("UnionOne"));
    assert!(!pruned.types.contains_key("Baz"));
}

/// `A` and `U` lead to each other, and `B` between them has nothing left. The one that is looked at first still has a
/// member that seems useful.
#[test]
fn prunes_circles_whatever_the_names_are() {
    for [a, b, u] in [["A", "B", "U"], ["U", "B", "A"], ["B", "A", "U"], ["U", "A", "B"]] {
        let sdl = format!("type Query {{ q: Int a: {a} }} type {a} {{ b: {b} }} type {b} {{ u: {u} }} union {u} = {a}");
        let pruned = transform(&schema(&sdl), |name, children| if name == b { Vec::new() } else { children });
        assert_eq!(member_names(&pruned, "Query"), ["q"], "{sdl}");
        for removed in [a, b, u] {
            assert!(!pruned.types.contains_key(removed), "{removed} of {sdl}");
        }
    }
}
