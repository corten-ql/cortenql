use super::{assert_errors, schema, validate, Expected};
use crate::schema::validation::namespace_type_constraints_rule::NamespaceTypeConstraintsRule;

fn check(rule: NamespaceTypeConstraintsRule, sdl: &str, expected: &[Expected<'_>]) {
    let sdl = format!(
        "directive @namespaceType on OBJECT  directive @connection on OBJECT  directive @edge on OBJECT
         directive @resolver on FIELD_DEFINITION  directive @fakeA on FIELD_DEFINITION
         directive @fakeB on FIELD_DEFINITION {sdl}"
    );
    assert_errors(&validate(rule, &schema(&sdl)), expected, &sdl);
}

#[test]
fn namespaces_nest_below_the_roots() {
    for sdl in [
        "type Query { listings: Listings }  type Listings @namespaceType { rooms: [Room] }  type Room { id: ID! }
         union SearchResult = Room",
        "type Query { listings: Listings }  type Listings @namespaceType { pricing: Pricing }
         type Pricing @namespaceType { currencies: [String] }",
        "type Query { name: String }  type Mutation { listings: Listings }
         type Listings @namespaceType { pricing: Pricing }  type Pricing @namespaceType { setCurrency: String }",
        "type Query { listings: Listings }  type Listings @namespaceType { rooms: Rooms }
         type Rooms @connection { id: ID! }",
    ] {
        check(NamespaceTypeConstraintsRule::default(), sdl, &[]);
    }
}

#[test]
fn a_field_with_a_namespace_is_plain() {
    for (field, expected) in [
        (
            "listings(region: String!): Listings",
            vec![("NAMESPACE_TYPE_FIELD_HAS_ARGS", &["Query.listings", "Listings"][..])],
        ),
        ("listings: [Listings]", vec![("NAMESPACE_TYPE_FIELD_IS_LIST", &["Query.listings", "Listings"])]),
        ("listings: Listings!", vec![("NAMESPACE_TYPE_FIELD_IS_NON_NULL", &["Query.listings", "Listings"])]),
        (
            "listings(filter: String): [Listings]",
            vec![("NAMESPACE_TYPE_FIELD_HAS_ARGS", &[]), ("NAMESPACE_TYPE_FIELD_IS_LIST", &[])],
        ),
        (
            "listings: Listings @resolver",
            vec![("NAMESPACE_TYPE_FIELD_HAS_CONFLICTING_RESOLVER", &["Query.listings", "@resolver"])],
        ),
        ("listings: Listings @fakeA", vec![]),
    ] {
        let sdl = format!("type Query {{ {field} }}  type Listings @namespaceType {{ a: Int }}");
        check(NamespaceTypeConstraintsRule::default(), &sdl, &expected);
    }
}

#[test]
fn the_conflicting_directives_can_be_set() {
    let rule = || NamespaceTypeConstraintsRule { conflicting_field_directives: vec!["fakeA".into(), "fakeB".into()] };
    let sdl = |directives: &str| {
        format!("type Query {{ listings: Listings {directives} }}  type Listings @namespaceType {{ a: Int }}")
    };
    let code = "NAMESPACE_TYPE_FIELD_HAS_CONFLICTING_RESOLVER";
    check(rule(), &sdl("@fakeA"), &[(code, &["@fakeA"])]);
    check(rule(), &sdl("@fakeA @fakeB"), &[(code, &["@fakeA", "@fakeB"])]);
    check(rule(), &sdl("@resolver"), &[]);
}

#[test]
fn a_namespace_has_one_parent() {
    let count = "NAMESPACE_TYPE_PARENT_COUNT_NOT_ONE";
    let parent = "NAMESPACE_TYPE_INVALID_PARENT";
    for (sdl, expected) in [
        ("type Query { name: String }", vec![(count, &["Listings"][..])]),
        (
            "type Query { listings1: Listings listings2: Listings }",
            vec![(count, &["Listings", "Query.listings1", "Query.listings2"])],
        ),
        ("type Query { listings: Listings }  type Mutation { listings: Listings }", vec![(count, &["Listings"])]),
        (
            "type Query { listings: Listings other: Other }  type Other @namespaceType { listings: Listings }",
            vec![(count, &["Listings", "Other.listings"])],
        ),
        ("type Query { room: Room }  type Room { listings: Listings }", vec![(parent, &["Room.listings", "Listings"])]),
        (
            "type Query { name: String }  type Mutation { a: Int }  type Room { listings: Listings }",
            vec![(parent, &["Room.listings"])],
        ),
    ] {
        let sdl = format!("{sdl} type Listings @namespaceType {{ a: Int }}");
        check(NamespaceTypeConstraintsRule::default(), &sdl, &expected);
    }
}

#[test]
fn a_namespace_is_nothing_else() {
    let conflict = "NAMESPACE_TYPE_HAS_CONFLICTING_DIRECTIVE";
    for (sdl, expected) in [
        (
            "type Query { listings: Listings }  type Listings @namespaceType @connection { a: Int }",
            (conflict, &["Listings", "@namespaceType", "@connection"][..]),
        ),
        (
            "type Query { listings: Listings }  type Listings @namespaceType @edge { node: Int }",
            (conflict, &["Listings", "@edge"]),
        ),
        (
            "type Query { listings: Listings }  type Listings @namespaceType { a: Int }  union Result = Listings",
            ("NAMESPACE_TYPE_IN_UNION", &["Listings", "Result"]),
        ),
    ] {
        check(NamespaceTypeConstraintsRule::default(), sdl, &[expected]);
    }
}

#[test]
fn a_namespace_does_not_contain_itself() {
    let code = "NAMESPACE_TYPE_CONTAINS_ITSELF";
    let to_itself = "type Query { a: Int }  type Films @namespaceType { films: Films }";
    check(NamespaceTypeConstraintsRule::default(), to_itself, &[(code, &["Films", "Films.films"])]);
    let circle = "type Query { a: Int }  type A @namespaceType { b: B }  type B @namespaceType { a: A }";
    let expected = [(code, &["'A'", "A.b, B.a"][..]), (code, &["'B'", "B.a, A.b"])];
    check(NamespaceTypeConstraintsRule::default(), circle, &expected);
    // The third one is below a circle, and is not part of it.
    let below = format!("{circle}  extend type B {{ c: C }}  type C @namespaceType {{ d: Int }}");
    check(NamespaceTypeConstraintsRule::default(), &below, &expected);
}
