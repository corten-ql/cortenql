use std::collections::BTreeSet;

use super::*;
use crate::case::{InputValue, TypeKind, TypeRef};
use crate::{coverage::Coverage, reference, scalars, validity};

/// The generator claims that its cases are valid. `apollo-compiler` and the checks of `validity` judge them.
#[test]
fn cases_are_valid() {
    for seed in 0..4000 {
        let case = GenConfig::default().generate(seed);
        if let Err(problem) = validity::check(&case) {
            panic!("seed {seed}: {problem}\n{}", case.to_json());
        }
    }
}

#[test]
fn subscriptions_are_valid() {
    let config =
        GenConfig { subscription_weight: 1.0, mutation_weight: 0.0, checker_weight: 0.2, ..GenConfig::default() };
    let mut count = 0;
    for seed in 0..1000 {
        let case = config.generate(seed);
        if let Err(problem) = validity::check(&case) {
            panic!("seed {seed}: {problem}\n{}", case.to_json());
        }
        count += usize::from(case.is_subscription());
    }
    assert!(count > 700, "{count}");
}

#[test]
fn cases_survive_the_corpus() {
    let subscriptions = GenConfig { subscription_weight: 1.0, ..GenConfig::default() };
    for seed in 0..200 {
        let case = if seed % 2 == 0 { GenConfig::default() } else { subscriptions.clone() }.generate(seed);
        assert_eq!(case, Case::from_json(&case.to_json()).unwrap());
    }
}

#[test]
fn a_seed_gives_one_case() {
    let config = GenConfig::default();
    assert_eq!(config.generate(7), config.generate(7));
    assert_ne!(config.generate(7), config.generate(8));
}

#[test]
fn an_exclusion_changes_nothing_but_the_variables() {
    let excluded = EXCLUDABLE.iter().map(ToString::to_string).collect::<BTreeSet<_>>();
    let mut changed = 0;
    for seed in 0..2000 {
        let full = GenConfig::default().generate(seed);
        let mut narrow = GenConfig { excluded: excluded.clone(), ..GenConfig::default() }.generate(seed);
        changed += usize::from(full != narrow);
        assert!(narrow.variables.iter().all(|(name, value)| full.variables[name] == *value));
        narrow.variables = full.variables.clone();
        for (narrow, full) in narrow.operation.operations.iter_mut().zip(&full.operation.operations) {
            for (narrow, full) in narrow.variables.iter_mut().zip(&full.variables) {
                if full.default == Some(InputValue::Null) {
                    narrow.default = full.default.clone();
                }
            }
        }
        assert_eq!(full, narrow);
    }
    assert!(changed > 10, "{changed}");
}

/// The reference executes what the generator makes, so each of its features can be counted.
#[test]
fn cases_are_interesting() {
    let mut coverage = Coverage::default();
    for seed in 0..2000 {
        let response = reference::execute(&GenConfig::default().generate(seed));
        coverage.add(response.features.keys().copied());
    }
    println!("{coverage}");
    coverage.check(&[("merge.selections", 5), ("propagation.root", 1), ("argument.variable", 10)]).unwrap();
}

/// What the curated schemas do not have enough of.
#[test]
fn random_schemas_are_interesting() {
    let mut coverage = Coverage::default();
    for seed in 0..1000 {
        let schema = random::schema(&GenConfig::default(), &mut Draw::new(seed));
        let mut features = BTreeSet::new();
        let mut saw_type = |ty: &TypeRef| {
            let (mut ty, mut depth) = (ty, 0);
            while let TypeRef::List(item) = ty.nullable() {
                features.insert(if item.is_non_null() { "list.of_non_null" } else { "list.of_nullable" });
                (ty, depth) = (item, depth + 1);
            }
            features.extend(["named", "list", "list.two", "list.three"].get(depth));
            features.extend((scalars::CORTENQL.iter().chain(scalars::BUILT_IN)).find(|name| **name == ty.name()));
        };
        for ty in &schema.types {
            let inputs = match &ty.kind {
                TypeKind::Input { fields, .. } => &fields[..],
                _ => &[],
            };
            let fields = schema.fields(&ty.name);
            fields.iter().for_each(|field| saw_type(&field.ty));
            inputs.iter().chain(fields.iter().flat_map(|field| &field.arguments)).for_each(|input| saw_type(&input.ty));
        }
        for ty in &schema.types {
            match &ty.kind {
                TypeKind::Interface { implements, .. } if !implements.is_empty() => {
                    features.insert("interface.implements");
                }
                TypeKind::Object { implements, .. } if implements.len() > 1 => {
                    features.insert("object.implements_several");
                }
                TypeKind::Union { .. } => {
                    features.insert("union");
                }
                TypeKind::Enum { .. } => {
                    features.insert("enum");
                }
                TypeKind::Input { one_of, fields } => {
                    features.insert(if *one_of { "input.one_of" } else { "input" });
                    features.extend(fields.iter().any(|field| field.ty.name() == ty.name).then_some("input.recursive"));
                    features.extend(fields.iter().any(|field| field.default.is_some()).then_some("input.default"));
                }
                _ => {}
            }
        }
        coverage.add(features);
    }
    println!("{coverage}");
    let required = [
        ("enum", 30),
        ("input.default", 20),
        ("input.one_of", 15),
        ("input.recursive", 8),
        ("interface.implements", 10),
        ("list.of_non_null", 40),
        ("list.of_nullable", 40),
        ("list.three", 40),
        ("object.implements_several", 15),
        ("union", 30),
    ];
    coverage.check(&required).unwrap();
    coverage.check(&scalars::CORTENQL.iter().map(|name| (*name, 15)).collect::<Vec<_>>()).unwrap();
}
