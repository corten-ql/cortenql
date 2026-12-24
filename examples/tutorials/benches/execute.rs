//! How long the engine takes for whole operations: `cargo bench -p tutorials` in the folder `examples`.
// `criterion_group!` makes a public function without documentation.
#![allow(missing_docs)]
use std::sync::Arc;

use cortenql::prelude::*;
use criterion::{criterion_group, criterion_main, Criterion};
use tutorials::batching::{module, Catalog, SCHEMA};

fn execute(c: &mut Criterion) {
    let runtime = tokio::runtime::Builder::new_current_thread().build().unwrap();
    let modules = vec![module(Arc::new(Catalog::default())).unwrap()];
    let cortenql = runtime
        .block_on(tutorials::start(SchemaConfiguration::from_sdl(SCHEMA), modules))
        .unwrap_or_else(|error| panic!("{error}"));
    let products = |count: usize, fields: &str| {
        let ids: Vec<_> = (0..count).map(|id| format!("\"p{id}\"")).collect();
        format!("{{ products(ids: [{}]) {{ {fields} }} }}", ids.join(", "))
    };
    for (name, query) in [
        ("introspection of the type name", "{ __typename }".to_owned()),
        ("1 node, 1 field", products(1, "name")),
        ("100 nodes in one batch, 1 field", products(100, "name")),
        ("100 nodes in one batch, 3 fields with a batched field resolver", products(100, "name price stock")),
        ("1000 nodes in one batch, 3 fields with a batched field resolver", products(1000, "name price stock")),
    ] {
        let run = || async {
            let result = cortenql.execute(ExecutionInput::new(query.clone()), &SchemaId::Base).await.unwrap();
            result.to_specification()
        };
        assert!(!runtime.block_on(run()).contains_key("errors"), "{name}");
        c.bench_function(name, |bencher| bencher.to_async(&runtime).iter(run));
    }
}

criterion_group!(benches, execute);
criterion_main!(benches);
