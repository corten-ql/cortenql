use super::{assert_errors, schema, validate, Expected};
use crate::schema::validation::parent_field_constraints_rule::ParentFieldConstraintsRule;

fn check(sdl: &str, expected: &[Expected<'_>]) {
    let sdl = format!(
        "directive @parent on FIELD_DEFINITION | INPUT_FIELD_DEFINITION
         directive @resolver(selective: Boolean = false, isSelective: Boolean = false) on FIELD_DEFINITION | OBJECT
         {sdl}"
    );
    assert_errors(&validate(ParentFieldConstraintsRule::default(), &schema(&sdl)), expected, &sdl);
}

#[test]
fn the_parent_contains_the_child() {
    for sdl in [
        "type Query { company: Company @resolver }  type Company { user: User }
         type User { nullable: Company @parent  required: Company! @parent }",
        "type Query { parent: Concrete @resolver }  interface Parent { id: ID }
         type Concrete implements Parent { id: ID child: Child }  type Child { parent: Parent @parent }",
        "type Query { parent: Parent @resolver }
         type Parent { child: Child! children: [Child!] groups: [[Child]] others: [Other] }
         type Child { parent: Parent @parent }  type Other { parent: Parent @parent }",
        "type Query { container: Container @resolver }  interface Container { child: Child }
         type Folder implements Container { child: Child }  type Archive implements Container { child: Child }
         type Child { parent: Container @parent }",
        "type Query { container: Container @resolver }  union Container = Folder | Archive
         type Folder { child: Child }  type Archive { child: Child }  type Child { parent: Container @parent }",
    ] {
        check(sdl, &[]);
    }
}

#[test]
fn parent_fields_are_plain_object_fields() {
    let company = "type Query { company: Company @resolver }  type Company { user: User }";
    for (sdl, expected) in [
        (
            "type User { withArg(id: ID): Company @parent  list: [Company] @parent }",
            vec![("PARENT_FIELD_HAS_ARGS", &["User.withArg"][..]), ("PARENT_FIELD_IS_LIST", &["User.list"])],
        ),
        ("type User { name: String @parent }", vec![("PARENT_FIELD_TYPE_NOT_COMPOSITE", &["User.name"])]),
        (
            "type User { a: Int }  input Parent { id: ID }  input Child { parent: Parent @parent }",
            vec![("PARENT_FIELD_ON_NON_OUTPUT_TYPE", &["Child.parent"]), ("PARENT_FIELD_TYPE_NOT_COMPOSITE", &[])],
        ),
        (
            "interface I { parent: Company @parent }  type User implements I { parent: Company }",
            vec![("PARENT_FIELD_ON_INTERFACE", &["I.parent", "Remove the field from the interface contract"])],
        ),
        (
            "interface I { parent: Company }  type User implements I { parent: Company @parent }",
            vec![(
                "PARENT_FIELD_IMPLEMENTED_INTERFACE_FIELD",
                &["User.parent", "@parent is not allowed on fields inherited from interfaces"],
            )],
        ),
        (
            "type User { parent: Company @parent @resolver }",
            vec![("PARENT_FIELD_HAS_CONFLICTING_RESOLVER", &["User.parent", "@resolver"])],
        ),
    ] {
        check(&format!("{company} {sdl}"), &expected);
    }
}

#[test]
fn a_child_has_no_other_parents() {
    let code = "PARENT_FIELD_CHILD_HAS_AMBIGUOUS_PARENT";
    let roots = "type Query { foo: Foo @resolver  foo2: Foo2 @resolver }  type Bar { parent: Foo @parent }";
    for (sdl, parts) in [
        ("type Foo { bar: Bar }  type Foo2 { bar2: Bar }", ["Bar.parent", "Foo2.bar2"]),
        ("type Foo { id: ID }  type Foo2 { bar: Bar }", ["Bar.parent", "Foo2.bar"]),
        ("type Foo { id: ID }  type Foo2 { id: ID }", ["Bar.parent", "<none>"]),
    ] {
        check(&format!("{roots} {sdl}"), &[(code, &parts)]);
    }
    check(
        "type Query { container: Container @resolver }  interface Container { child: Child }
         type Folder implements Container { child: Child }  type Archive implements Container { child: Child }
         type Child { parent: Folder @parent }",
        &[(code, &["Child.parent"])],
    );
}

#[test]
fn the_parent_is_not_from_a_selective_resolver() {
    let code = "PARENT_FIELD_TARGET_HAS_SELECTIVE_RESOLVER";
    let rest = "type Bar { parent: Foo @parent }";
    let foo = "type Foo { child: Bar }";
    for (sdl, expected) in [
        (format!("type Query {{ foo: Foo @resolver(selective: false) }} {foo}"), None),
        (format!("type Query {{ foo: Foo @resolver(selective: true) }} {foo}"), Some(["Bar.parent", "Query.foo"])),
        (
            "type Query { foo: Foo }  type Foo @resolver(isSelective: true) { child: Bar }".to_owned(),
            Some(["Bar.parent", "Foo"]),
        ),
        (
            format!("type Query {{ in: Container @resolver(isSelective: true) }}  type Container {{ foo: Foo }} {foo}"),
            Some(["Bar.parent", "Query.in"]),
        ),
        (
            format!(
                "type Query {{ in: Container @resolver(selective: true) }}
                 type Container {{ foo: Foo @resolver(selective: false) }} {foo}"
            ),
            None,
        ),
    ] {
        let expected: Vec<Expected> = expected.iter().map(|parts| (code, &parts[..])).collect();
        check(&format!("{sdl} {rest}"), &expected);
    }
}
