// Ported from ConstraintsTest.kt. Tests that check one rule in several steps are combined.
use apollo_compiler::ast::{Argument, Directive, Value};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::IllegalArgumentException;
use cortenql_graphql::masked_set::MaskedSet;
use serde_json::json;

use super::{failure, map, plain_schema};
use crate::api::JsonMap;
use crate::runtime::constraints::Constraints::{self, Drop, Unconstrained};
use crate::runtime::constraints::{conditional_directive_variable_name, is_conditional_directive, Ctx, Resolution};

fn name(name: &str) -> Name {
    Name::new(name).unwrap()
}
fn types(names: &[&str]) -> MaskedSet<Name> {
    MaskedSet::new(names.iter().map(|n| name(n)))
}
fn directive(directive_name: &str, value: Value) -> Node<Directive> {
    let arguments = vec![Node::new(Argument { name: name("if"), value: Node::new(value) })];
    Node::new(Directive { name: name(directive_name), arguments })
}
fn skip_if(value: bool) -> Node<Directive> {
    directive("skip", Value::Boolean(value))
}
fn include_if(value: bool) -> Node<Directive> {
    directive("include", Value::Boolean(value))
}
fn skip_var() -> Node<Directive> {
    directive("skip", Value::Variable(name("var")))
}
fn include_var() -> Node<Directive> {
    directive("include", Value::Variable(name("var")))
}
fn of(directives: &[Node<Directive>]) -> Constraints {
    Constraints::new(directives, None).unwrap()
}
fn var(value: bool) -> JsonMap {
    map(json!({ "var": value }))
}

#[track_caller]
fn assert_solves(expected: Resolution, constraints: &Constraints, var: Option<bool>, parents: Option<&[&str]>) {
    let variables = var.map(self::var);
    let parent_types = parents.map(types);
    let ctx = Ctx { variables: variables.as_ref(), parent_types: parent_types.as_ref() };
    assert_eq!(expected, constraints.solve(ctx));
}
use Resolution::{Collect, Unsolved};

#[test]
fn without_context() {
    assert_solves(Collect, &Unconstrained, None, None);
    assert_solves(Resolution::Drop, &Drop, None, None);
    assert_eq!(Unconstrained, of(&[]));
    assert!(Resolution::Drop.is_drop() && !Collect.is_drop() && !Unsolved.is_drop());
}

#[test]
fn drop_stays_drop() {
    assert_eq!(Drop, Drop.with_directive(&skip_if(false)).unwrap());
    assert_eq!(Drop, Drop.narrow_types(&types(&["Foo"])));
    assert_eq!(Drop, Drop.clear_types());
    assert_eq!(Drop, Drop.and(Drop));
    assert_eq!(Drop, Unconstrained.and(Drop));
    assert_eq!(Drop, Drop.and(Unconstrained));
}

#[test]
fn directives_that_always_drop() {
    for directives in [vec![skip_if(true)], vec![include_if(false)], vec![skip_var(), include_var()]] {
        assert_eq!(Drop, of(&directives));
        assert_eq!(Drop, Unconstrained.with_directives(&directives).unwrap());
    }
    assert_solves(Collect, &of(&[skip_if(false), include_if(true)]), None, None);
}

#[test]
fn directives_with_variables() {
    let (skip, include) = (of(&[skip_var()]), of(&[include_var()]));
    assert_solves(Unsolved, &skip, None, None);
    assert_solves(Resolution::Drop, &skip, Some(true), None);
    assert_solves(Collect, &skip, Some(false), None);
    assert_solves(Resolution::Drop, &include, Some(false), None);
    assert_solves(Collect, &include, Some(true), None);

    // Null is not true, so `@skip` keeps the selection and `@include` leaves it out.
    let null = map(json!({ "var": null }));
    let ctx = Ctx { variables: Some(&null), parent_types: None };
    assert_eq!((Collect, Resolution::Drop), (skip.solve(ctx), include.solve(ctx)));
}

#[test]
fn conditional_directives() {
    let custom = directive("notConditional", Value::Variable(name("ignored")));
    assert!(is_conditional_directive(&skip_var()) && is_conditional_directive(&include_var()));
    assert!(!is_conditional_directive(&custom));
    assert_eq!(Some(name("var")), conditional_directive_variable_name(&skip_var()).unwrap());
    assert_eq!(Some(name("var")), conditional_directive_variable_name(&include_var()).unwrap());
    assert_eq!(None, conditional_directive_variable_name(&include_if(true)).unwrap());
    assert_eq!(None, conditional_directive_variable_name(&custom).unwrap());
    assert_eq!(Unconstrained, of(&[custom]));
    failure::<IllegalArgumentException>(Unconstrained.with_directive(&directive("skip", Value::Null)));
}

#[test]
fn narrow_types() {
    let foo = Unconstrained.narrow_types(&types(&["Foo"]));
    assert_eq!(Drop, foo.narrow_types(&types(&["Bar"])));
    assert_eq!(foo, foo.narrow_types(&types(&["Foo"])));
    assert_solves(Collect, &Unconstrained.narrow_types(&types(&["Bar", "Foo"])), None, Some(&["Foo"]));
    assert_solves(Resolution::Drop, &foo, None, Some(&["Bar"]));
    assert_solves(Unsolved, &foo, None, Some(&["Foo", "Bar"]));
    assert_solves(Collect, &foo, None, None);
    assert_solves(Collect, &foo, None, Some(&[]));
}

#[test]
fn clear_types() {
    assert_eq!(Unconstrained, Unconstrained.clear_types());
    let foo = Unconstrained.narrow_types(&types(&["Foo"]));
    assert_solves(Collect, &foo.clear_types(), None, Some(&["Bar"]));
    let cleared = foo.with_directive(&skip_var()).unwrap().clear_types();
    assert_solves(Unsolved, &cleared, None, None);
    assert_solves(Unsolved, &cleared, None, Some(&["Bar"]));
}

#[test]
fn narrow_to_impls() {
    let schema = plain_schema(
        "type Query { empty: Int }
         interface Animal { name: String }
         type Dog implements Animal { name: String }
         type Cat implements Animal { name: String }",
    );
    let animal = Unconstrained.narrow_to_impls("Animal", &schema).unwrap();
    assert_solves(Collect, &animal, None, Some(&["Dog"]));
    assert_solves(Collect, &animal, None, Some(&["Cat"]));
    assert_eq!(Drop, Drop.narrow_to_impls("Animal", &schema).unwrap());
}

#[test]
fn and() {
    let foo = Unconstrained.narrow_types(&types(&["Foo"]));
    let bar = Unconstrained.narrow_types(&types(&["Bar"]));
    let both = Unconstrained.narrow_types(&types(&["Foo", "Bar"]));
    let skip = of(&[skip_var()]);

    let solved = foo.clone().and(skip.clone());
    assert_solves(Collect, &solved, Some(false), Some(&["Foo"]));
    assert_solves(Resolution::Drop, &solved, Some(true), Some(&["Foo"]));
    assert_solves(Resolution::Drop, &solved, Some(false), Some(&["Bar"]));
    assert_solves(Unsolved, &solved, None, Some(&["Foo"]));

    let narrowed = both.clone().and(skip).narrow_types(&types(&["Foo"]));
    assert_solves(Collect, &narrowed, Some(false), Some(&["Foo"]));
    assert_solves(Resolution::Drop, &narrowed, Some(false), Some(&["Bar"]));

    let cleared = foo.clone().and(bar.with_directive(&skip_var()).unwrap()).clear_types();
    assert_solves(Collect, &cleared, Some(false), Some(&["Foo"]));
    assert_solves(Collect, &cleared, Some(false), Some(&["Bar"]));
    assert_solves(Unsolved, &cleared, None, Some(&["Foo"]));

    let with_directive = foo.and(both).with_directive(&skip_var()).unwrap();
    assert_solves(Collect, &with_directive, Some(false), Some(&["Foo"]));
    assert_solves(Resolution::Drop, &with_directive, Some(true), Some(&["Foo"]));
    assert_solves(Resolution::Drop, &with_directive, Some(false), Some(&["Bar"]));
}

/// A query can repeat a condition on each level. Then it still counts once.
#[test]
fn the_same_directive_twice() {
    let once = of(&[skip_var()]);
    assert_eq!(once, once.with_directive(&skip_var()).unwrap());
}
