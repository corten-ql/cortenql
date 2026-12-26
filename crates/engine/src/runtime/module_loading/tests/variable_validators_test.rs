// Ported from FromArgumentVariablesHaveValidPathsTest.kt, FromFieldVariablesHaveValidPathsTest.kt and
// FromFieldVariablesAreNotConditionsTest.kt
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;
use serde_json::json;

use super::{at, registry, Variables};
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::{constant, from_selection_set_variables, FromArgument, VariablesResolver};
use crate::runtime::module_loading::executor_validator::RequiredSelectionsValidationCtx;
use crate::runtime::module_loading::validator::Validator;
use crate::runtime::module_loading::variable_validators::{
    FromArgumentVariablesHaveValidPaths, FromFieldVariablesAreNotConditions, FromFieldVariablesHaveValidPaths,
    InvalidVariableException, VariablesHaveOneType,
};
use crate::runtime::tests::mock_registry::MockRegistry;
use crate::runtime::tests::{failure, map, plain_schema};

#[track_caller]
fn invalid(result: Result<(), Throwable>) -> InvalidVariableException {
    failure::<InvalidVariableException>(result).downcast_ref::<InvalidVariableException>().unwrap().clone()
}

/// Validates a checker on the field. The variables are given with the path of their argument.
fn check_arguments(sdl: &str, field: &str, selections: &str, variables: &[(&str, &str)]) -> Result<(), Throwable> {
    let variable = |&(name, path): &(&str, &str)| -> Arc<dyn VariablesResolver> {
        let path = path.split('.').map(str::to_owned).collect();
        Arc::new(FromArgument::new(name, path).unwrap())
    };
    let variables = variables.iter().map(variable).collect();
    let mock = MockRegistry::default().field_checker(field, selections, variables);
    let context = RequiredSelectionsValidationCtx { coordinate: at(field), registry: registry(mock) };
    FromArgumentVariablesHaveValidPaths::new(plain_schema(sdl)).validate(&context)
}

type ArgumentCase = (&'static str, &'static str, &'static str, &'static [(&'static str, &'static str)]);

#[test]
fn valid_variables_from_arguments() {
    let simple = "type Query { foo(x: Int!): Int!, bar(y: Int): Int }";
    let nested = "input UserInput { name: String!, age: Int! }
        input NestedInput { user: UserInput!, count: Int! }
        type Query { foo(input: NestedInput!): String!, bar(name: String!): String }";
    let lists = "type Query {
        foo(single: String!, nullable: String, strings: [String!]!, flags: [Boolean!], nested: [[String!]]): String
        list(items: [String!]!): String
        nullableList(items: [String!]): String
        nestedList(items: [[String!]!]!): String
        nullableItems(items: [String]!): String
        acceptFlags(items: [Boolean!]): String
        acceptNested(items: [[String!]]): String
    }";
    let conditions = "type Query { foo(on: Boolean!): String!, bar: String }";
    let cases: &[ArgumentCase] = &[
        (simple, "Query.foo", "bar(y: $x)", &[("x", "x")]),
        (simple, "Query.foo", "bar(y: $myVar)", &[("myVar", "x")]),
        (
            "scalar Any  type Query { foo(x: Int!): Int, bar(y: Any): Int }",
            "Query.foo",
            "bar(y: { a: $x })",
            &[("x", "x")],
        ),
        (nested, "Query.foo", "bar(name: $userName)", &[("userName", "input.user.name")]),
        (
            nested,
            "Query.foo",
            "bar(name: $userName)",
            &[("userName", "input.user.name"), ("userAge", "input.user.age")],
        ),
        (
            "type BarObject { buzz(buzzArg: String!): String } type Query { foo(x: String!): String!, bar: BarObject }",
            "Query.foo",
            "bar { buzz(buzzArg: $buzz) }",
            &[("buzz", "x")],
        ),
        (
            "type Query { getUser(id: ID!): String }
             type Mutation { createUser(name: String!): String!, updateUser(id: ID!, data: String): String }",
            "Mutation.createUser",
            "updateUser(data: $userData)",
            &[("userData", "name")],
        ),
        (
            "input UserInput { name: String!, age: Int! }
             type Query { createUser(input: UserInput!): String!, foo(nameArg: String!, ageArg: Int!): String }",
            "Query.foo",
            "createUser(input: { name: $userName, age: $userAge })",
            &[("userName", "nameArg"), ("userAge", "ageArg")],
        ),
        (conditions, "Query.foo", "bar @include(if: $c)", &[("c", "on")]),
        (conditions, "Query.foo", "bar @skip(if: $c)", &[("c", "on")]),
        // The argument has a default value.
        ("type Query { foo(x: Int): String, bar(y: Int! = 42): String }", "Query.foo", "bar(y: $v)", &[("v", "x")]),
        (
            "input OneOfInput @oneOf { stringOption: String, intOption: Int }
             type Query { foo(nonNull: String!, nullable: String): String, test(input: OneOfInput!): String }",
            "Query.foo",
            "a: test(input: { stringOption: $a }) b: test(input: { stringOption: $b })",
            &[("a", "nonNull"), ("b", "nullable")],
        ),
        (lists, "Query.foo", "list(items: $item)", &[("item", "single")]),
        (lists, "Query.foo", "nullableList(items: $item)", &[("item", "single")]),
        (lists, "Query.foo", "nestedList(items: $item)", &[("item", "strings")]),
        (lists, "Query.foo", "nullableItems(items: $item)", &[("item", "single")]),
        // A null is the whole list and not an item of it.
        (lists, "Query.foo", "nullableList(items: $item)", &[("item", "nullable")]),
        (
            lists,
            "Query.foo",
            "acceptFlags(items: $flags) acceptNested(items: $nested)",
            &[("flags", "flags"), ("nested", "nested")],
        ),
    ];
    for (sdl, field, selections, variables) in cases {
        check_arguments(sdl, field, selections, variables).unwrap_or_else(|error| panic!("{selections}: {error}"));
    }
}

#[test]
fn invalid_variables_from_arguments() {
    let users = "input UserInput { name: String!, age: Int! } input Inp { users: [UserInput!]! }
        type Query { foo(user: UserInput!, users: [UserInput!]!, inp: Inp): String! }";
    let lists = "type Query {
        foo(nullable: String, strings: [String!]!, flags: [Boolean!]): String
        acceptFlags(items: [Boolean!]!): String
        list(items: [String!]!): String
        nullableItems(items: [String]!): String
        single(item: String!): String
    }";
    let mismatch = "Type mismatch: variable";
    let in_list = "Path traversal through lists is not supported";
    let cases: &[(ArgumentCase, &str)] = &[
        (
            ("type Query { foo(x: Int!): Int!, bar(y: String): String }", "Query.foo", "bar(y: $x)", &[("x", "x")]),
            mismatch,
        ),
        (
            ("type Query { foo(x: Int!): Int!, bar: String }", "Query.foo", "bar", &[("missing", "missing")]),
            "Argument 'missing' does not exist",
        ),
        (
            (users, "Query.foo", "foo", &[("invalid", "user.invalidField")]),
            "Field 'invalidField' does not exist in input type 'UserInput' at path 'user'",
        ),
        ((users, "Query.foo", "foo", &[("userName", "users.name")]), in_list),
        ((users, "Query.foo", "foo", &[("userName", "inp.users.name")]), in_list),
        (
            ("type Query { foo(x: String!): String! }", "Query.foo", "foo", &[("nested", "x.missing")]),
            "Cannot traverse to field 'missing' from non-object type 'String'",
        ),
        (("type Query { foo(x: Int): Int, bar(y: Int!): Int }", "Query.foo", "bar(y: $x)", &[("x", "x")]), mismatch),
        (
            (
                "input MyInput { x: Int! } type Query { foo(myInput: MyInput): Int, bar(y: Int!): Int }",
                "Query.foo",
                "bar(y: $x)",
                &[("x", "myInput.x")],
            ),
            mismatch,
        ),
        (
            (
                "input Outer { inner: Inner } input Inner { x: Int! }
                 type Query { foo(outer: Outer!): Int, bar(y: Int!): Int }",
                "Query.foo",
                "bar(y: $x)",
                &[("x", "outer.inner.x")],
            ),
            mismatch,
        ),
        (
            (
                "input UserInput { name: String!, age: Int! }
                 type Query { createUser(input: UserInput!): String!, foo(nameArg: String!): String }",
                "Query.foo",
                "createUser(input: { name: $userName, age: $userAge })",
                &[("userName", "nameArg"), ("userAge", "nameArg")],
            ),
            "input field 'UserInput.age' expecting type 'Int!'",
        ),
        ((lists, "Query.foo", "acceptFlags(items: $flags)", &[("flags", "flags")]), mismatch),
        ((lists, "Query.foo", "list(items: $item)", &[("item", "nullable")]), mismatch),
        ((lists, "Query.foo", "nullableItems(items: $item)", &[("item", "nullable")]), mismatch),
        ((lists, "Query.foo", "single(item: $items)", &[("items", "strings")]), mismatch),
        (
            (
                "type Query { foo(x: String!): Int!, bar(y: Int): Int }",
                "Query.foo",
                "fragment Main on Query { ...QueryFields } fragment QueryFields on Query { bar(y: $x) }",
                &[("x", "x")],
            ),
            mismatch,
        ),
        (
            (
                "type Query { foo: String }
                 type User { updateName(name: Int!): String!, updateProfile(data: String): String }",
                "User.updateName",
                "fragment Main on User { ...F } fragment F on User { updateProfile(data: $userName) }",
                &[("userName", "name")],
            ),
            mismatch,
        ),
    ];
    for ((sdl, field, selections, variables), reason) in cases {
        let error = invalid(check_arguments(sdl, field, selections, variables));
        assert!(error.reason.contains(reason), "{error}");
        assert_eq!(at(field), error.coordinate);
    }
    let error = invalid(check_arguments(users, "Query.foo", "foo", &[("v", "missing")]));
    let expected = "Invalid configuration for field `Query.foo` variable `v`: Argument 'missing' does not exist.";
    assert_eq!(expected, error.to_string());
}

/// The selections of one resolver or type checker, with variables from fields.
#[derive(Default, Clone, Copy)]
struct Selections<'a> {
    object: Option<&'a str>,
    query: Option<&'a str>,
    /// With the paths in the object selections, and in the query selections.
    from_object: &'a [(&'a str, &'a str)],
    from_query: &'a [(&'a str, &'a str)],
}
impl Selections<'_> {
    fn context(&self, coordinate: &str) -> RequiredSelectionsValidationCtx {
        let type_name = at(coordinate).type_name;
        let parse = |type_name: &str, text: Option<&str>| text.map(|text| parse_selections(type_name, text).unwrap());
        let (object, query) = (parse(&type_name, self.object), parse("Query", self.query));
        let objects = self.from_object.iter().map(|(name, path)| SelectionSetVariable::from_object_field(*name, *path));
        let queries = self.from_query.iter().map(|(name, path)| SelectionSetVariable::from_query_field(*name, *path));
        let arguments = ["short", "long"].map(|name| SelectionSetVariable::from_argument(name, name));
        let is_used = |argument: &SelectionSetVariable| {
            [self.object, self.query].into_iter().flatten().any(|text| text.contains(&format!("${}", argument.name())))
        };
        let variables: Vec<_> = objects.chain(queries).chain(arguments.into_iter().filter(is_used)).collect();
        let resolvers = from_selection_set_variables(object.as_ref(), query.as_ref(), &variables, false, None).unwrap();
        let mut mock = MockRegistry::default();
        if let Some(object) = self.object {
            mock = match coordinate.contains('.') {
                true => mock.field_resolver(coordinate, object, resolvers.clone()),
                false => mock.type_checker(coordinate, object, resolvers.clone()),
            };
        }
        if let Some(query) = self.query {
            mock = mock.field_resolver_on("Query", coordinate, query, resolvers);
        }
        RequiredSelectionsValidationCtx { coordinate: at(coordinate), registry: registry(mock) }
    }
}

/// Validates object selections that use the variable `$var`, which has the value at `path`.
fn check_path(sdl: &str, coordinate: &str, object: &str, path: &str) -> Result<(), Throwable> {
    let selections = Selections { object: Some(object), from_object: &[("var", path)], ..Default::default() };
    FromFieldVariablesHaveValidPaths::new(plain_schema(sdl)).validate(&selections.context(coordinate))
}

#[test]
fn valid_variables_from_fields() {
    let cases = [
        ("type Query { x: Int, y(a: Int): Int, z: Int }", "y(a: $var), z", "z"),
        // Any type fits inside a value of a custom scalar.
        ("scalar Any  type Query { y(a: Any): Int, z: String }", "y(a: { b: [$var] }), z", "z"),
        ("type Query { x: Int, y(a: Int): Int, z: Query, w: Int }", "y(a: $var), z { w }", "z.w"),
        ("type Query { x: Int, y(a: [Int]): Int, z: [Int] }", "y(a: $var), z", "z"),
        ("type Query { x: Int, y(a: [E]): Int, z: [E] }, enum E { A }", "y(a: $var), z", "z"),
        ("type Query { x: Int, y(a: [[Int]]): Int, z: [[Int]] }", "y(a: $var), z", "z"),
        ("type Query { x: Int, y(a: Int!): Int, z: Int! }", "y(a: $var), myz: z", "myz"),
        ("type Query { x: Int, y(a: Int!): Int, z(w: Int!): Int! }", "y(a: $var), z1: z(w: 1), z2: z(w: 2)", "z2"),
        ("type Query { x: Int, y(a: Int!): Int, z: Query!, w: Int! }", "y(a: $var), myz: z { myw: w }", "myz.myw"),
        ("type Query { x: Int, y(inp: Inp!): Int, z: Int! } input Inp { w: Int! }", "y(inp: { w: $var }), z", "z"),
        ("type Query { x: Int, y(a: Int): Int, z: Int! }", "y(a: $var), z", "z"),
        ("type Query { x: Int, y(a: Int = 0): Int, z: Int }", "y(a: $var), z", "z"),
        // Only one field of the input is set, so null is fine as long as the engine checks it later.
        ("type Query { y(inp: Inp!): Int, z: Int } input Inp @oneOf { x: Int }", "y(inp: { x: $var }), z", "z"),
        ("type Query { y(inp: Inp!): Int, z: Int! } input Inp @oneOf { x: Int }", "y(inp: { x: $var }), z", "z"),
        (
            "type Query { y(inp1: Inp1!): Int, z: Int } input Inp1 { inp2: Inp2! } input Inp2 @oneOf { x: Int }",
            "y(inp1: { inp2: { x: $var } }), z",
            "z",
        ),
        ("type Query { x: Int, y(a: Int!): Int, z: Query!, w: Int! }", "y(a: $var), z { ... on Query { w } }", "z.w"),
        (
            "type Query implements I { y(a: Int!): Int, z: Query!, w: Int! } interface I { w: Int! }",
            "y(a: $var), z { ... on I { w } }",
            "z.w",
        ),
        ("type Query { y(a: Int!): Int, z: Query!, w: Int! }", "y(a: $var), z { __typename }, z { w }", "z.w"),
        ("type Query { y(a: Int!): Int, z: Query!, w: Int! }", "y(a: $var), z { w w }", "z.w"),
        (
            "type Query implements I { y(a: Int!): Int, z: I!, w: Int! } interface I { w: Int! }",
            "y(a: $var), z { w }",
            "z.w",
        ),
        ("type Query { y(a: [Int]): Int, z: Int! }", "y(a: $var), z", "z"),
        ("type Query { y(a: [Int]!): Int, z: Int! }", "y(a: $var), z", "z"),
        ("type Query { y(a: [Int!]!): Int, z: Int! }", "y(a: $var), z", "z"),
        ("type Query { y(a: [Int]): Int, z: Int }", "y(a: $var), z", "z"),
        ("type Query { y(a: [[Int]]): Int, z: [Int]! }", "y(a: $var), z", "z"),
        ("type Query { y(a: [[Int]]): Int, z: [Int] }", "y(a: $var), z", "z"),
        ("type Query { y(a: Int!): Int!, z: Int! }", "y(a: $var), z @skip(if: false)", "z"),
        ("type Query { y(a: Int!): Int!, z: Int! }", "y(a: $var), z @include(if: true)", "z"),
        ("type Query { y(a: Int): Int!, z: Int! }", "y(a: $var), z @include(if: $long)", "z"),
        ("type Query { y(a: Int!): Int!, z: Int! }", "y(a: $var), z, z @include(if: $long)", "z"),
    ];
    for (sdl, selections, path) in cases {
        check_path(sdl, "Query.y", selections, path).unwrap_or_else(|error| panic!("{selections} in {sdl}: {error}"));
    }
}

#[test]
fn invalid_variables_from_fields() {
    let incompatible = "Types not compatible";
    let lossy = "lossy type condition";
    let conditional = "select it without a condition";
    let cases = [
        ("type Query { y(a: Int): Int, z: [Query], w: Int }", "y(a: $var), z { w }", "z.w", "Cannot traverse list"),
        ("type Query { y(inp: Inp!): Int, z: Int! } input Inp { w: Int! }", "y(inp: $var), z", "z", incompatible),
        ("type Query { y(a: Int): Int, z: Obj } type Obj { x: Int }", "y(a: $var), z { x }", "z", "must terminate"),
        ("type Query { y(a: [Int]): Int, z: [Obj] } type Obj { x: Int }", "y(a: $var), z { x }", "z", "must terminate"),
        ("type Query { y(a: Int!): Int, z: Int }", "y(a: $var), z", "z", incompatible),
        // A null does not become the default value.
        ("type Query { y(a: Int! = 0): Int, z: Int }", "y(a: $var), z", "z", incompatible),
        ("type Query { y(a: [Int]!): Int, z: Int }", "y(a: $var), z", "z", incompatible),
        // A null on the way makes the value null.
        ("type Query { y(a: Int!): Int, z: Query, w: Int! }", "y(a: $var), z { w }", "z.w", incompatible),
        (
            "type Query implements I { y(a: Int!): Int, z: I!, w: Int! } interface I { w: Int! }",
            "y(a: $var), z { ... on Query { w } }",
            "z.w",
            lossy,
        ),
        (
            "type Query implements I { y(a: Int): Int, z: I!, w: Int! } interface I { w: Int! }",
            "y(a: $var), z { ... on Query { w } }",
            "z.w",
            lossy,
        ),
        (
            "type Query { y(a: Int!): Int, z: U1!, w: Int! } union U1 = Query union U2 = Query",
            "y(a: $var), z { ... on U2 { ... on Query { w } } }",
            "z.w",
            lossy,
        ),
        // The condition is on the way to the value.
        (
            "type Query implements I { y(a: Int): Int, z: I!, w: Int! } interface I { w: Int! }",
            "y(a: $var), z { ... on Query { z { w } } }",
            "z.z.w",
            lossy,
        ),
        // Neither interface is a part of the other.
        (
            "type Query implements I & J { y(a: Int): Int, z: I!, w: Int! }
             type Other implements I { w: Int! } type Another implements J { w: Int! }
             interface I { w: Int! } interface J { w: Int! }",
            "y(a: $var), z { ... on J { w } }",
            "z.w",
            lossy,
        ),
        ("type Query { y(a: [Int]): Int, z: [Boolean] }", "y(a: $var), z", "z", incompatible),
        // A condition can leave the value out, on its way as well.
        ("type Query { y(a: Int!): Int!, z: Int! }", "y(a: $var), z @skip(if: $short)", "z", conditional),
        (
            "type Query { y(a: Int!): Int!, z: Query!, w: Int! }",
            "y(a: $var), z { ... @include(if: $long) { w } }",
            "z.w",
            conditional,
        ),
        ("type Query { y(a: Int!): Int!, z: Int! }", "y(a: $var), z @skip(if: true)", "z", "No selection found"),
        ("type Query { y(a: Int!): Int!, z: Int! }", "y(a: $var), z @include(if: false)", "z", "No selection found"),
        (
            "type Query { y(a: Int!): Int, z: Query!, w: String! }",
            "fragment Main on Query { y(a: $var), ...F } fragment F on Query { z { w } }",
            "z.w",
            incompatible,
        ),
    ];
    for (sdl, selections, path, reason) in cases {
        let error = invalid(check_path(sdl, "Query.y", selections, path));
        assert!(error.reason.contains(reason), "{error}");
    }
    let sdl = "type Query { x: Int } type User { id: String!, updateName(name: Int!): String!, username: String! }";
    let selections = "fragment Main on User { ...F } fragment F on User { updateName(name: $var), username }";
    let error = invalid(check_path(sdl, "User.id", selections, "username"));
    assert!(error.reason.contains(incompatible), "{error}");
    // Type checkers are validated too.
    let sdl = "type Query { y(a: Int): Int, z: [Query], w: Int }";
    let error = invalid(check_path(sdl, "Query", "y(a: $var), z { w }", "z.w"));
    assert!(error.to_string().contains("for type `Query`"), "{error}");
}

#[test]
fn variables_from_fields_of_other_selections() {
    let validate = |sdl: &str, coordinate: &str, selections: Selections| {
        FromFieldVariablesHaveValidPaths::new(plain_schema(sdl)).validate(&selections.context(coordinate))
    };
    let sdl = "type Query { x: Int, y(a: Int!): Int!, z(c: Int): Query!, w: Int! }
        type Obj { x: Int, y(a: Int!): Int! }";
    let same_type = Selections {
        object: Some("y(a: $var)"),
        query: Some("z { w }"),
        from_query: &[("var", "z.w")],
        ..Default::default()
    };
    validate(sdl, "Query.x", same_type).unwrap();
    let other_type = Selections { query: Some("w"), from_query: &[("var", "w")], ..same_type };
    validate(sdl, "Obj.x", other_type).unwrap();
    // The object and the query can have fields with the same name.
    let same_path = Selections {
        object: Some("y(a: $var) w"),
        query: Some("w"),
        from_object: &[("var", "w")],
        ..Default::default()
    };
    validate("type Query { w: String } type Obj { x: Int y(a: Int!): Int! w: Int! }", "Obj.x", same_path).unwrap();
    let ambiguous = Selections {
        object: Some("y(a: $var), z(c: 0) { w }"),
        query: Some("z(c: 1) { w }"),
        from_object: &[("var", "z.w")],
        ..Default::default()
    };
    let error = invalid(validate(sdl, "Query.x", ambiguous));
    assert!(error.reason.contains("Ambiguous source"), "{error}");
}

#[test]
fn a_resolver_and_a_checker_can_have_the_same_variable() {
    let sdl = "type Query { x: Int, y(a: Int!): Int, z: Int!, w: String! }";
    let validate = |of_checker: &str| {
        let variables = |selections: &str| {
            let selections = parse_selections("Query", selections).unwrap();
            let variable = SelectionSetVariable::from_object_field("var", "z");
            from_selection_set_variables(Some(&selections), None, &[variable], false, None).unwrap()
        };
        let of_resolver = "y(a: $var), z";
        let mock = MockRegistry::default()
            .field_resolver("Query.x", of_resolver, variables(of_resolver))
            .field_checker("Query.x", of_checker, variables(of_checker));
        let context = RequiredSelectionsValidationCtx { coordinate: at("Query.x"), registry: registry(mock) };
        FromFieldVariablesHaveValidPaths::new(plain_schema(sdl)).validate(&context)
    };
    validate("y(a: $var), z").unwrap();
    assert!(invalid(validate("y(a: $var), z: w")).reason.contains("Types not compatible"));
}

#[test]
fn conditions_on_variables_from_fields() {
    let cases = [
        ("Query.x", Some("y @skip(if: $var), z"), None),
        ("Query", Some("y @skip(if: $var), z"), None),
        ("Foo.x", Some("z"), Some("y @include(if: $var)")),
        ("Query.x", Some("z, n { ... on Query @skip(if: $var) { y } }"), None),
        ("Query.x", Some("fragment Main on Query { z ...F } fragment F on Query { y @include(if: $var) }"), None),
        ("Query.x", Some("fragment Main on Query { z ...F @skip(if: $var) } fragment F on Query { y }"), None),
        (
            "Query.x",
            Some("fragment Main on Query { z ...F @skip(if: false) } fragment F on Query { y @include(if: $var) }"),
            None,
        ),
        ("Query.x", Some("fragment Main on Query { z ...F ...F @include(if: $var) } fragment F on Query { y }"), None),
    ];
    for (coordinate, object, query) in cases {
        let selections = Selections { object, query, from_object: &[("var", "z")], ..Default::default() };
        let error = invalid(FromFieldVariablesAreNotConditions.validate(&selections.context(coordinate)));
        assert_eq!("var", error.variable_name);
    }
    let from_query =
        Selections { query: Some("y @include(if: $var), q"), from_query: &[("var", "q")], ..Default::default() };
    invalid(FromFieldVariablesAreNotConditions.validate(&from_query.context("Query.x")));

    for object in ["y(a: $var), z", "y(a: $var) @include(if: true), z @skip(if: false)"] {
        let selections = Selections { object: Some(object), from_object: &[("var", "z")], ..Default::default() };
        FromFieldVariablesAreNotConditions.validate(&selections.context("Query.x")).unwrap();
    }
}

#[test]
fn conditions_on_other_variables() {
    let validate = |mock| {
        let context = RequiredSelectionsValidationCtx { coordinate: at("Query.x"), registry: registry(mock) };
        FromFieldVariablesAreNotConditions.validate(&context)
    };
    let variables = |selections: &str, variable: SelectionSetVariable| -> Variables {
        let selections = parse_selections("Query", selections).unwrap();
        from_selection_set_variables(Some(&selections), None, &[variable], false, None).unwrap()
    };
    let argument = variables("y", SelectionSetVariable::from_argument("var", "b"));
    validate(MockRegistry::default().field_resolver("Query.x", "y @skip(if: $var)", argument)).unwrap();

    // Another variable with the same name belongs to the checker.
    let field = || SelectionSetVariable::from_object_field("v", "z");
    let same_name = MockRegistry::default()
        .field_resolver("Query.x", "z, sink(a: $v)", variables("z, sink(a: $v)", field()))
        .field_checker("Query.x", "y @skip(if: $v)", vec![constant(map(json!({ "v": true })))]);
    validate(same_name).unwrap();

    let text = "y @skip(if: $v), z";
    assert_eq!(
        "v",
        invalid(validate(MockRegistry::default().field_resolver("Query.x", text, variables(text, field()))))
            .variable_name
    );
    let error = invalid(validate(MockRegistry::default().field_checker("Query.x", text, variables(text, field()))));
    assert!(error.reason.contains("found in checker required selections"), "{error}");
}

#[test]
fn a_variable_for_a_list_and_a_single_value() {
    let sdl = "type Query { x(id: ID!): Int, one(id: ID): Int, list(ids: [ID!]): Int }";
    let validate = |selections: &str| {
        let variables: Variables = vec![Arc::new(FromArgument::new("v", vec!["id".into()]).unwrap())];
        let mock = MockRegistry::default().field_resolver("Query.x", selections, variables);
        let context = RequiredSelectionsValidationCtx { coordinate: at("Query.x"), registry: registry(mock) };
        VariablesHaveOneType::new(plain_schema(sdl)).validate(&context)
    };
    validate("one(id: $v), list(ids: [$v])").unwrap();
    let error = invalid(validate("one(id: $v), list(ids: $v)"));
    assert_eq!("v", error.variable_name);
    assert!(error.reason.contains("ID and [ID!] need two variables"), "{error}");
}
