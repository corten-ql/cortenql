//! Section 6.3 of `docs/test-system-design.md`: what Viaduct adds to GraphQL. Resolvers and checkers read what they
//! require, and their result depends on all of it, so a wrong value there changes the response.
use viaduct_conformance::property::check;
use viaduct_conformance_model::gen::GenConfig;

fn config() -> GenConfig {
    GenConfig {
        undeclared_field_resolver_weight: 0.35,
        requirement_weight: 0.7,
        batching_weight: 0.4,
        node_weight: 0.3,
        checker_weight: 0.2,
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
    ];
    check("viaduct", config(), &required);
}

/// Selective resolvers give only what is selected, and the engine asks again for what something requires later.
#[test]
fn selective_resolvers() {
    let required = [("selective", 20), ("node", 8)];
    check("selective", GenConfig { selective_weight: 0.6, ..config() }, &required);
}
