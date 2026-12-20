//! Section 6.3 of `docs/test-system-design.md`: what CortenQL adds to GraphQL. Resolvers and checkers read what they
//! require, and their result depends on all of it, so a wrong value there changes the response.
use cortenql_conformance::adapter;
use cortenql_conformance::property::{check, check_by};
use cortenql_conformance::runtime::without_panic;
use cortenql_conformance_model::case::{Case, FieldSelection, Requirement, Selection, VariableSource};
use cortenql_conformance_model::gen::GenConfig;

fn config() -> GenConfig {
    GenConfig {
        undeclared_field_resolver_weight: 0.35,
        requirement_weight: 0.7,
        batching_weight: 0.4,
        node_weight: 0.3,
        checker_weight: 0.2,
        reference_weight: 0.3,
        ..GenConfig::default()
    }
}

#[test]
fn requirements_nodes_batches_and_checkers() {
    let required = [
        ("requires.object", 8),
        ("requires.query", 8),
        ("requires.variable", 1),
        ("requires.failed", 2),
        ("fetched_before", 8),
        ("node", 8),
        ("node.again", 4),
        ("checker.denies", 12),
        ("checker.denies_resolver", 2),
        ("checker.lets_resolver_read", 1),
        ("checker.mutation", 1),
        ("subquery", 4),
    ];
    check("cortenql", config(), &required);
}

/// Selective resolvers give only what is selected, and the engine asks again for what something requires later.
#[test]
fn selective_resolvers() {
    let required = [("selective", 20), ("node", 8)];
    check("selective", GenConfig { selective_weight: 0.6, ..config() }, &required);
}

/// Section 6.6: the engine refuses a module with a mistake when it starts, and does not panic.
#[test]
fn mistakes_at_startup() {
    type Mistake = fn(&mut Case) -> bool;
    let mistakes: [(&'static str, Mistake); 7] = [
        ("requires_itself", |case| {
            let Some(resolver) = case.resolvers.iter_mut().find(|r| !r.requires.object.is_empty()) else {
                return false;
            };
            let (type_name, field) = resolver.coordinate.split_once('.').expect("it is a coordinate");
            let definition = case.schema.field(type_name, field).expect("the case is valid");
            let is_simple = definition.arguments.is_empty() && !case.schema.is_composite(definition.ty.name());
            resolver.requires.object.extend(is_simple.then(|| select(field)));
            is_simple
        }),
        ("unknown_field", |case| {
            let mut sets = declared(case).flat_map(|requires| [&mut requires.object, &mut requires.query]);
            sets.find(|set| !set.is_empty()).map(|set| set.push(select("nothing"))).is_some()
        }),
        ("unknown_field_of_checker", |case| {
            let mut sets = case.checkers.iter_mut().map(|checker| &mut checker.requires.object);
            sets.find(|set| !set.is_empty()).map(|set| set.push(select("nothing"))).is_some()
        }),
        ("variable_from_nowhere", |case| {
            let mut variables = declared(case).flat_map(|requires| &mut requires.variables);
            variables.next().map(|variable| variable.from = VariableSource::Argument("nothing".into())).is_some()
        }),
        ("variable_without_definition", |case| {
            declared(case)
                .find(|requires| !requires.variables.is_empty())
                .map(|requires| requires.variables.clear())
                .is_some()
        }),
        ("selective_mutation", |case| {
            let mut resolvers = case.resolvers.iter_mut();
            let found = resolvers.find(|resolver| resolver.coordinate.starts_with("Mutation."));
            found.map(|resolver| resolver.is_selective = true).is_some()
        }),
        ("mutation_requires", |case| {
            let mut resolvers = case.resolvers.iter_mut();
            let found = resolvers.find(|resolver| resolver.coordinate.starts_with("Mutation."));
            found.map(|resolver| resolver.requires.object.push(select("__typename"))).is_some()
        }),
    ];
    let judge = |case: &Case, number: u64| {
        let (name, plant) = mistakes[number as usize % mistakes.len()];
        let mut wrong = case.clone();
        if !plant(&mut wrong) {
            return Ok(None);
        }
        match without_panic(&wrong, || adapter::engine(&wrong).is_err()) {
            Ok(true) => Ok(Some(name)),
            Ok(false) => Err(format!("{name}: the engine starts")),
            Err(problem) => Err(format!("{name}: {problem}")),
        }
    };
    let required = mistakes.map(|(name, _)| (name, 1));
    check_by("startup", config(), &required, judge, |_| String::new());
}
/// What resolvers declare that they require. A mutation asks for it when it runs.
fn declared(case: &mut Case) -> impl Iterator<Item = &mut Requirement> {
    let resolvers = case.resolvers.iter_mut().filter(|resolver| !resolver.coordinate.starts_with("Mutation."));
    resolvers.map(|resolver| &mut resolver.requires)
}
fn select(field: &str) -> Selection {
    let (alias, arguments, conditions, selections) = Default::default();
    Selection::Field(FieldSelection { alias, name: field.into(), arguments, conditions, selections })
}
