// Ported from ResolverSelectionSetsAreProperlyTypedTest.kt, SelectiveResolverNotAllowedOnMutationsTest.kt,
// CheckerSelectionSetsAreProperlyTypedTest.kt and CheckerSelectionSetsDoNotSelectParentFieldsTest.kt
use std::sync::Arc;

use cortenql_errors::throwable::Throwable;

use super::{assert_contains, at, required_with, schema, TestChecker, TestResolver};
use crate::api::checker_executor::CheckerSelectionSets;
use crate::api::engine_schema::EngineSchema;
use crate::api::required_selection_set::RequiredSelectionSet;
use crate::api::selection_set_variable::SelectionSetVariable;
use crate::api::selections_parser::parse_selections;
use crate::api::variables_resolver::from_selection_set_variables;
use crate::runtime::tenant_loading::checker_validators::*;
use crate::runtime::tenant_loading::executor_validator::{
    CheckerExecutorValidationCtx, FieldResolverExecutorValidationCtx,
};
use crate::runtime::tenant_loading::resolver_validators::*;
use crate::runtime::tenant_loading::validator::Validator;
use crate::runtime::tests::failure;

fn resolver_schema() -> EngineSchema {
    schema(
        "extend type Query { currentUser: User }
         extend type Mutation { updateUser: User, namespace: MutationNamespace }
         type MutationNamespace @namespaceType { updateUser: User }
         type User { id: ID!, name: String }",
    )
}
fn resolver_context(type_name: &str, field: &str, executor: TestResolver) -> FieldResolverExecutorValidationCtx {
    FieldResolverExecutorValidationCtx { coordinate: (type_name.into(), field.into()), executor: Arc::new(executor) }
}

/// The selections are written as a type and its selections.
fn check_types(
    (type_name, field): (&str, &str),
    object: Option<(&str, &str)>,
    query: Option<(&str, &str)>,
) -> Result<(), Throwable> {
    let required = |(type_name, selections): (&str, &str)| required_with(type_name, selections, vec![], false);
    let executor =
        TestResolver { object: object.map(required), query: query.map(required), ..TestResolver::new("test") };
    let context = resolver_context(type_name, field, executor);
    ResolverSelectionSetsAreProperlyTyped::new(resolver_schema()).validate(&context)
}

#[test]
fn types_of_resolver_selections() {
    let name = ("User", "name");
    let (user, query) = (("User", "id"), ("Query", "currentUser { id }"));
    check_types(name, None, None).unwrap();
    check_types(name, Some(user), None).unwrap();
    check_types(name, None, Some(query)).unwrap();
    check_types(name, Some(user), Some(query)).unwrap();
    let error = |object, query| failure::<BadResolverSelectionSetTypeException>(check_types(name, object, query));
    let object_type = "Object selection type (Query) does not match coordinate type (User)";
    let query_type = "Query selection type (User) does not match query type (Query)";
    assert_eq!(object_type, (*error(Some(query), None)).to_string());
    assert_eq!(query_type, (*error(None, Some(user))).to_string());
    assert_eq!(format!("{object_type} and {query_type}"), (*error(Some(query), Some(user))).to_string());
}

#[test]
fn mutations_require_no_selections() {
    for type_name in ["Mutation", "MutationNamespace"] {
        let field = (type_name, "updateUser");
        check_types(field, None, None).unwrap();
        let on_object = check_types(field, Some((type_name, "updateUser { id }")), None);
        for error in [on_object, check_types(field, None, Some(("Query", "currentUser { id }")))] {
            let error = failure::<BadResolverSelectionSetTypeException>(error);
            let coordinate = format!("{type_name}.updateUser");
            assert_contains(&error, &[&coordinate, "must not declare object or query selections"]);
        }
    }
}

#[test]
fn selective_resolvers_of_mutations() {
    let validate = |type_name, is_selective| {
        let executor = TestResolver { is_selective, ..TestResolver::new("test") };
        let context = resolver_context(type_name, "updateUser", executor);
        SelectiveResolverNotAllowedOnMutations::new(resolver_schema()).validate(&context)
    };
    for type_name in ["Mutation", "MutationNamespace"] {
        failure::<SelectiveResolverOnMutationException>(validate(type_name, true));
        validate(type_name, false).unwrap();
    }
    validate("User", true).unwrap();
}

fn checker_context(coordinate: &str, checker: TestChecker) -> CheckerExecutorValidationCtx {
    CheckerExecutorValidationCtx { coordinate: at(coordinate), executor: Arc::new(checker) }
}

#[test]
fn types_of_checker_selections() {
    let schema = schema(
        "extend type Query { currentUser: User }
         type User { id: ID!, name: String } type Post { title: String } type Comment { body: String }",
    );
    let validate = |required: &[(&str, &str, &str)]| {
        let context = checker_context("User", TestChecker::requiring(required));
        CheckerSelectionSetsAreProperlyTyped::new(schema.clone()).validate(&context)
    };
    let (user, query) = (("user", "User", "id"), ("query", "Query", "currentUser { id }"));
    let (post, comment) = (("post", "Post", "title"), ("comment", "Comment", "body"));
    for required in [vec![], vec![user], vec![user, ("other", "User", "name")], vec![query], vec![user, query]] {
        validate(&required).unwrap();
    }
    for (required, types) in [
        (vec![post], "([Post])"),
        (vec![comment, post], "([Comment, Post])"),
        (vec![user, query, post], "([Post])"),
        (vec![query, post, comment], "([Post, Comment])"),
    ] {
        let error = failure::<BadCheckerSelectionSetTypeException>(validate(&required));
        assert_contains(&error, &["Type checker for User has selection types", types]);
    }
    let absent = TestChecker(CheckerSelectionSets::from_iter([("absent".to_owned(), None)]));
    CheckerSelectionSetsAreProperlyTyped::new(schema).validate(&checker_context("User", absent)).unwrap();
}

fn parent_schema() -> EngineSchema {
    schema(
        "extend type Query { currentUser: User }
         type User { id: ID, name: String, company: Company, parent: Company @parent, echo(a: String): String }
         type Company { name: String, owner: User }",
    )
}
fn check_parents(required: &[(&str, &str, &str)]) -> Result<(), Throwable> {
    let context = checker_context("User", TestChecker::requiring(required));
    CheckerSelectionSetsDoNotSelectParentFields::new(parent_schema()).validate(&context)
}

#[test]
fn checkers_do_not_select_parent_fields() {
    for (type_name, selections) in [
        ("User", "id parent { name }"),
        ("User", "company { owner { parent { name } } }"),
        ("User", "... on User { parent { name } }"),
        ("User", "... { parent { name } }"),
        ("User", "id @include(if: false) parent @skip(if: true) { name }"),
        ("User", "fragment Main on User { ...F } fragment F on User { parent { name } }"),
        ("Query", "currentUser { parent { name } }"),
        // Other validators report what does not exist.
        ("User", "nmae parent { name }"),
    ] {
        let error = check_parents(&[("rss", type_name, selections)]);
        let error = failure::<ParentFieldInCheckerSelectionSetException>(error);
        assert_contains(&error, &["Type checker for User selects @parent fields (rss: [User.parent])"]);
    }
    check_parents(&[
        ("object", "User", "id company { name owner { id } }"),
        ("query", "Query", "currentUser { name }"),
        ("cyclic", "User", "fragment Main on User { ...F } fragment F on User { company { owner { ...F } } }"),
        ("unknown", "User", "... on Nope { parent { name } }"),
    ])
    .unwrap();
}

#[test]
fn variables_of_checkers_do_not_select_parent_fields() {
    let text = "echo(a: $v) parent { name }";
    let selections = parse_selections("User", text).unwrap();
    let variable = SelectionSetVariable::from_object_field("v", "parent.name");
    let variables = from_selection_set_variables(Some(&selections), None, &[variable], true, None).unwrap();
    let using = parse_selections("User", "echo(a: $v)").unwrap();
    let required = RequiredSelectionSet::new(using, variables, true).unwrap();
    let checker = TestChecker(CheckerSelectionSets::from_iter([("variables".to_owned(), Some(Arc::new(required)))]));
    let context = checker_context("User", checker);
    let error = CheckerSelectionSetsDoNotSelectParentFields::new(parent_schema()).validate(&context);
    let error = failure::<ParentFieldInCheckerSelectionSetException>(error);
    assert_contains(&error, &["variables: [User.parent]"]);
}

#[test]
fn checkers_are_not_on_parent_fields() {
    let validate = |coordinate| {
        let context = checker_context(coordinate, TestChecker::default());
        CheckersAreNotOnParentFields::new(parent_schema()).validate(&context)
    };
    validate("User").unwrap();
    validate("User.id").unwrap();
    let error = failure::<CheckerOnParentFieldException>(validate("User.parent"));
    assert_contains(&error, &["Field checker for User.parent is registered on a @parent field"]);
}
