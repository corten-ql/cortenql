use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use apollo_compiler::Name;
use cortenql_errors::throwable::Throwable;

use crate::graphql_schema::ChildKey;
use crate::schema_scope_validation_error::SchemaScopeValidationError;
use crate::scope_directive_parser::{ElementScopeMetadata, ScopeDirectiveParser};
use crate::scope_visitors::{
    traverse, FilterChildrenVisitor, SchemaTransformations, SchemaVisitor, ValidateRequiredScopesVisitor,
    ValidateScopesVisitor, VisitedType,
};
use crate::tests::{names, schema};

fn set(scopes: &[&str]) -> BTreeSet<String> {
    scopes.iter().map(|s| s.to_string()).collect()
}

// ---- Traversal ----

#[test]
fn visits_types_in_the_order_of_graphql_java() {
    struct Log(Vec<String>);
    impl SchemaVisitor for Log {
        fn enter(&mut self, visited: &VisitedType, _: &mut SchemaTransformations) -> Result<(), Throwable> {
            let mark = if visited.retained_by_directive { "@" } else { "" };
            self.0.push(format!("{mark}{}", visited.name));
            Ok(())
        }
        fn leave(&mut self, visited: &VisitedType, _: &mut SchemaTransformations) -> Result<(), Throwable> {
            self.0.push(format!("/{}", visited.name));
            Ok(())
        }
    }
    let schema = schema(
        "
        directive @d(x: In) on OBJECT
        input In { e: E }
        enum E { A }
        type Query { b: B }
        type B implements I { x(arg: Arg): C i: Int }
        interface I { i: Int }
        input Arg { i: Int }
        type C { b: B }
        ",
    );
    let mut log = Log(Vec::new());
    traverse(&schema, &mut SchemaTransformations::default(), &mut [&mut log]).unwrap();
    assert_eq!(
        log.0.join(" "),
        "@In @E /E /In Arg /Arg B I /I C /C /B Query /Query",
        "directives first, then types by name, then the roots, each type once"
    );
}

// ---- Filtering ----

type Members<'a> = &'a [(&'a str, &'a [&'a str])];

fn metadata(type_name: &str, members: Members, inaccessible: Members) -> ElementScopeMetadata {
    let convert = |members: Members| -> BTreeMap<String, Vec<ChildKey>> {
        let key = |name: &&str| match name.strip_prefix("Type__") {
            Some(name) => ChildKey::Type(Name::new_unchecked(name)),
            None => ChildKey::Member(Name::new_unchecked(name)),
        };
        members.iter().map(|(scope, names)| (scope.to_string(), names.iter().map(key).collect())).collect()
    };
    ElementScopeMetadata {
        type_name: type_name.to_owned(),
        elements_for_scopes: convert(members),
        inaccessible_elements_for_scopes: convert(inaccessible),
    }
}

/// Filters to "test-scope" with the given members in scope, and returns what each type keeps.
fn filter(sdl: &str, include_inaccessible: bool, types: &[ElementScopeMetadata]) -> HashMap<String, Vec<String>> {
    let schema = schema(sdl);
    let lookup = |name: &str| Ok(types.iter().find(|m| m.type_name == name).cloned().map(Rc::new));
    let applied_scopes = set(&["test-scope"]);
    let mut visitor = FilterChildrenVisitor {
        applied_scopes: &applied_scopes,
        metadata: &lookup,
        include_inaccessible_fields: include_inaccessible,
    };
    let mut result = SchemaTransformations::unchanged(&schema);
    traverse(&schema, &mut result, &mut [&mut visitor]).unwrap();
    result.element_children.iter().map(|(name, children)| (name.to_string(), names(children))).collect()
}

fn in_scope(type_name: &str, members: &[&str]) -> ElementScopeMetadata {
    metadata(type_name, &[("test-scope", members)], &[])
}

fn out_of_scope(type_name: &str) -> ElementScopeMetadata {
    metadata(type_name, &[], &[])
}

#[test]
fn an_object_type_without_fields_in_scope_becomes_empty() {
    let sdl = "type Query { one: AType two: String } type AType { one: String two: String }";
    let kept = filter(sdl, false, &[in_scope("Query", &["one", "two"]), out_of_scope("AType")]);
    assert_eq!(kept["Query"], ["one", "two"]);
    assert!(kept["AType"].is_empty());
}

#[test]
fn scoped_full_view_only_retains_inaccessible_fields_in_applied_scopes() {
    let sdl = "
        directive @inaccessible on FIELD_DEFINITION
        type Query { publicHiddenField: String @inaccessible internalHiddenField: String @inaccessible }
    ";
    let query = metadata(
        "Query",
        &[("test-scope", &[])],
        &[("test-scope", &["publicHiddenField"]), ("other-scope", &["internalHiddenField"])],
    );
    assert_eq!(filter(sdl, true, std::slice::from_ref(&query))["Query"], ["publicHiddenField"]);
    assert!(filter(sdl, false, &[query])["Query"].is_empty());
}

#[test]
fn filters_fields_from_type_extensions() {
    let sdl = "
        type Query { one: AType two: String }
        type AType { one: String two: String }
        extend type AType { three: String }
    ";
    let kept = filter(sdl, false, &[in_scope("Query", &["one", "two"]), in_scope("AType", &["three"])]);
    assert_eq!(kept["Query"], ["one", "two"]);
    assert_eq!(kept["AType"], ["three"]);
    assert!(filter(sdl, false, &[out_of_scope("AType")])["AType"].is_empty());
}

#[test]
fn filters_interfaces() {
    let sdl = "
        type Query { a: AType c: CType }
        interface OneInterface { one: String }
        interface TwoInterface { two: String }
        type AType implements OneInterface { one: String }
        type CType implements OneInterface & TwoInterface { one: String two: String }
    ";
    let types = [
        in_scope("Query", &["a", "c"]),
        in_scope("OneInterface", &["one"]),
        out_of_scope("TwoInterface"),
        in_scope("AType", &["one", "Type__OneInterface"]),
        in_scope("CType", &["one", "two", "Type__OneInterface"]),
    ];
    let kept = filter(sdl, false, &types);
    assert_eq!(kept["OneInterface"], ["one"]);
    assert!(kept["TwoInterface"].is_empty());
    assert_eq!(kept["AType"], ["one", "OneInterface"]);
    assert_eq!(kept["CType"], ["one", "two", "OneInterface"]);
}

#[test]
fn filters_enum_values() {
    let sdl = "
        type Query { one: SomeEnum two: AnotherEnum }
        enum AnotherEnum { ONE TWO THREE }
        enum SomeEnum { A B C }
    ";
    let kept = filter(sdl, false, &[in_scope("SomeEnum", &["A", "B"]), out_of_scope("AnotherEnum")]);
    assert_eq!(kept["SomeEnum"], ["A", "B"]);
    assert!(kept["AnotherEnum"].is_empty());
}

#[test]
fn filters_union_members() {
    let sdl = "
        type Query { one: SomeUnion two: AnotherUnion }
        union AnotherUnion = Bim
        union SomeUnion = Foo | Bar | Baz
        type Foo { one: String }
        type Bar { one: String }
        type Baz { one: String }
        type Bim { one: String }
    ";
    let kept = filter(sdl, false, &[in_scope("SomeUnion", &["Type__Foo", "Type__Bar"]), out_of_scope("AnotherUnion")]);
    assert_eq!(kept["SomeUnion"], ["Foo", "Bar"]);
    assert!(kept["AnotherUnion"].is_empty());
}

#[test]
fn filters_types_that_nothing_in_scope_refers_to() {
    let sdl = "
        type Query { one: AType two: CType }
        type AType { one: String two: String }
        type BType { one: String two: CType three: DType }
        type CType { one: String }
        type DType { one: String }
    ";
    let types = [
        in_scope("Query", &["one", "two"]),
        in_scope("AType", &["one"]),
        out_of_scope("BType"),
        in_scope("CType", &["one"]),
        out_of_scope("DType"),
    ];
    let kept = filter(sdl, false, &types);
    assert_eq!(kept["AType"], ["one"]);
    assert!(kept["BType"].is_empty());
    assert_eq!(kept["CType"], ["one"]);
    assert!(kept["DType"].is_empty());
}

// ---- Validation ----

const SCOPE: &str =
    "directive @scope(to: [String!]!) repeatable on OBJECT | INPUT_OBJECT | ENUM | INTERFACE | UNION | SCALAR";

fn validate_scopes(sdl: &str) -> Result<(), Throwable> {
    let schema = schema(&format!("{SCOPE} {sdl}"));
    let valid_scopes = set(&["myscope", "otherscope"]);
    let parser = ScopeDirectiveParser::new(&schema, &valid_scopes);
    let mut visitor =
        ValidateScopesVisitor { schema: &schema, valid_scopes: &valid_scopes, scope_directive_parser: &parser };
    traverse(&schema, &mut SchemaTransformations::default(), &mut [&mut visitor])
}

fn assert_directive_retained_type_error(sdl: &str) {
    let error = validate_scopes(sdl).unwrap_err();
    assert!(error.downcast_ref::<SchemaScopeValidationError>().unwrap().directive_retained_type, "{error}");
}

#[test]
fn rejects_scoped_input_types_used_by_a_directive() {
    assert_directive_retained_type_error(
        r#"
        input MyInput @scope(to: ["myscope"]) { foo: Int }
        directive @dirWithInput(x: MyInput) on OBJECT
        type Query @dirWithInput(x: {foo: 42}) { placeholder: Int }
        "#,
    );
}

#[test]
fn rejects_scoped_enum_types_used_by_a_directive() {
    assert_directive_retained_type_error(
        r#"
        enum MyEnum @scope(to: ["myscope"]) { Foo }
        directive @dirWithEnum(x: MyEnum) on OBJECT
        type Query @dirWithEnum(x: Foo) { placeholder: Int }
        "#,
    );
}

#[test]
fn allows_wildcard_scoped_types_used_by_a_directive() {
    validate_scopes(
        r#"
        scalar MyScalar @scope(to:["*"])
        enum MyEnum @scope(to: ["*"]) { Foo }
        input MyInput @scope(to: ["*"]) { foo: Int }
        directive @dirWithScalar(x: MyScalar) on OBJECT
        directive @dirWithEnum(x: MyEnum) on OBJECT
        directive @dirWithInput(x: MyInput) on OBJECT
        type Query @dirWithScalar(x: 4) @dirWithEnum(x: Foo) @dirWithInput(x: {foo: 42}) { placeholder: Int }
        "#,
    )
    .unwrap();
}

fn validate_required_scopes(sdl: &str) -> Result<(), Throwable> {
    let schema = schema(&format!("{SCOPE} {sdl}"));
    let valid_scopes = set(&["publicScope"]);
    let parser = ScopeDirectiveParser::new(&schema, &valid_scopes);
    traverse(&schema, &mut SchemaTransformations::default(), &mut [&mut ValidateRequiredScopesVisitor(&parser)])
}

#[test]
fn root_types_must_have_a_scope() {
    let error = validate_required_scopes("type Query { hello: String }").unwrap_err();
    assert!(error.is::<SchemaScopeValidationError>());
    assert!(error.to_string().contains("No scope directive found for element with name: Query"), "{error}");
    assert!(error.to_string().ends_with(&format!("test.graphqls:1:{}", SCOPE.len() + 2)), "{error}");
}

#[test]
fn only_root_types_must_have_a_scope() {
    for scope in ["publicScope", "*"] {
        validate_required_scopes(&format!(
            r#"
            type Query @scope(to: ["{scope}"]) {{ scopedQuery: String }}
            type Mutation @scope(to: ["{scope}"]) {{ scopedMutation: String @deprecated }}
            type Subscription @scope(to: ["{scope}"]) {{ scopedSubscription: String @deprecated }}
            type AType {{ id: String }}
            "#
        ))
        .unwrap();
    }
}
