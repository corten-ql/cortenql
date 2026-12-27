use super::{assert_errors, schema, validate, Expected};
use crate::schema::validation::parent_field_constraints_rule::ParentFieldConstraintsRule;

fn check(sdl: &str, expected: &[Expected<'_>]) {
    let sdl = format!(
        "directive @parent on FIELD_DEFINITION | INPUT_FIELD_DEFINITION
         directive @resolver on FIELD_DEFINITION | OBJECT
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
        "type Query { shelf: Shelf @resolver }  interface Item { a: Int }  type Shelf { items: [Item] }
         type Book implements Item { a: Int shelf: Shelf @parent }",
        "type Query { shelf: Shelf @resolver }  union Item = Book  type Shelf { items: [Item] }
         type Book { shelf: Shelf @parent }",
    ] {
        check(sdl, &[]);
    }
}

/// A comment on a video is never below a post.
#[test]
fn an_interface_has_to_lead_from_the_parent() {
    let sdl = |target: &str| {
        format!(
            "type Query {{ video: Video @resolver }}  interface Comment {{ text: String }}
            type Post {{ title: String }}  type Video {{ comments: [Comment] }}
            type VideoComment implements Comment {{ text: String above: {target} @parent }}"
        )
    };
    check(&sdl("Video"), &[]);
    check(&sdl("Post"), &[("PARENT_FIELD_CHILD_HAS_AMBIGUOUS_PARENT", &["VideoComment.above", "'Post'"])]);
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
