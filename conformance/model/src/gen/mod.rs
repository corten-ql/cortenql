//! Generators of cases, as a `proptest` strategy.
//!
//! A strategy that is composed of small ones shrinks badly here, because almost everything depends on the schema
//! and selections depend on each other through merging. So a case is drawn from one seed, in the order schema,
//! world, behaviours, operation, variables. [`crate::shrink`] then shrinks the case itself and not the draws.
mod behaviours;
pub mod exclusion;
pub mod mutation;
pub mod operation;
mod random;
mod requirements;
pub mod schemas;
mod subscription;
mod values;
mod world;

use std::collections::BTreeSet;

use proptest::prelude::Rng;
use proptest::strategy::{NewTree, Strategy, ValueTree};
use proptest::test_runner::TestRunner;

pub use exclusion::EXCLUDABLE;
pub use operation::used_variables;

use crate::case::{Case, InputSpec, JsonMap, SchemaSpec};
use crate::shrink::Shrinker;

/// Random decisions from a seed. The numbers are those of SplitMix64, so that a seed gives the same case with
/// every version of every dependency.
#[derive(Debug, Clone)]
pub struct Draw {
    state: u64,
}
impl Draw {
    /// The decisions of this seed.
    pub fn new(seed: u64) -> Self {
        Self { state: seed }
    }
    fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9e37_79b9_7f4a_7c15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
        z ^ (z >> 31)
    }
    /// A number below the limit, which must not be 0.
    pub fn below(&mut self, limit: usize) -> usize {
        (self.next() % limit as u64) as usize
    }
    /// A number in the range, including both ends.
    pub fn range(&mut self, (from, to): (usize, usize)) -> usize {
        from + self.below(to - from + 1)
    }
    /// True with this probability.
    pub fn chance(&mut self, weight: f64) -> bool {
        ((self.next() >> 11) as f64) < weight * (1u64 << 53) as f64
    }
    /// One of the items, of which there must be one.
    pub fn pick<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        &items[self.below(items.len())]
    }
}

/// What the generator prefers. The names are those of upstream's `configs.kt` where it has the same knob. A
/// weight is a probability.
#[derive(Debug, Clone)]
pub struct GenConfig {
    /// The names of the curated schemas to choose from. See [`schemas::curated`].
    pub schemas: Vec<&'static str>,
    /// That the schema is a random one and not a curated one.
    pub random_schema_weight: f64,
    /// The most selections in a selection set.
    pub selection_set_size: usize,
    /// How deep selections are nested. Fragments do not count.
    pub max_selection_set_depth: usize,
    /// That a selection is an inline fragment.
    pub inline_fragment_weight: f64,
    /// That an inline fragment has no type condition.
    pub untyped_inline_fragment_weight: f64,
    /// That a selection is a fragment spread.
    pub fragment_spread_weight: f64,
    /// That a spread gets a new fragment and not one that exists.
    pub fragment_definition_weight: f64,
    /// That a field has an alias.
    pub alias_weight: f64,
    /// That a field is selected again that is already selected at the same place in the response.
    pub merge_weight: f64,
    /// That a selection is `__typename`.
    pub typename_weight: f64,
    /// That a selection has `@skip`, `@include` or both.
    pub condition_weight: f64,
    /// That a value of an argument, or a part of it, is a variable.
    pub variable_weight: f64,
    /// That an input is null where it can be.
    pub explicit_null_value_weight: f64,
    /// That the document has further operations.
    pub operation_count_weight: f64,
    /// That the operation is a mutation, if the schema has any.
    pub mutation_weight: f64,
    /// That a query becomes a subscription.
    pub subscription_weight: f64,
    /// That a nullable value of the world is null.
    pub implicit_null_value_weight: f64,
    /// That a field gives null against its type, or has such an item.
    pub null_non_nullable_weight: f64,
    /// That a field fails.
    pub resolver_exception_weight: f64,
    /// That a field below the root has a resolver.
    pub undeclared_field_resolver_weight: f64,
    /// That the value of a field has to be waited for.
    pub latency_weight: f64,
    /// That a field gives a value of another kind, or an object of an impossible type.
    pub wrong_kind_weight: f64,
    /// That a variable, or a part of it, has a value that need not fit.
    pub wrong_variable_weight: f64,
    /// That an object type is a node.
    pub node_weight: f64,
    /// That a field or an object type has a checker.
    pub checker_weight: f64,
    /// That a resolver requires selections.
    pub requirement_weight: f64,
    /// That a resolver accepts batches.
    pub batching_weight: f64,
    /// That a resolver is selective.
    pub selective_weight: f64,
    /// That resolvers give references to root fields.
    pub reference_weight: f64,
    /// Features that a finding excludes. The decisions for them are still drawn, so that a seed gives the same
    /// case otherwise.
    pub excluded: BTreeSet<String>,
}
impl Default for GenConfig {
    fn default() -> Self {
        Self {
            schemas: schemas::curated().iter().map(|(name, _)| *name).collect(),
            random_schema_weight: 0.5,
            selection_set_size: 4,
            max_selection_set_depth: 4,
            inline_fragment_weight: 0.12,
            untyped_inline_fragment_weight: 0.3,
            fragment_spread_weight: 0.12,
            fragment_definition_weight: 0.5,
            alias_weight: 0.3,
            merge_weight: 0.2,
            typename_weight: 0.06,
            condition_weight: 0.1,
            variable_weight: 0.3,
            explicit_null_value_weight: 0.1,
            operation_count_weight: 0.1,
            mutation_weight: 0.3,
            subscription_weight: 0.0,
            implicit_null_value_weight: 0.1,
            null_non_nullable_weight: 0.03,
            resolver_exception_weight: 0.05,
            undeclared_field_resolver_weight: 0.15,
            latency_weight: 0.3,
            wrong_kind_weight: 0.0,
            wrong_variable_weight: 0.0,
            node_weight: 0.0,
            checker_weight: 0.0,
            requirement_weight: 0.0,
            batching_weight: 0.0,
            selective_weight: 0.0,
            reference_weight: 0.0,
            excluded: BTreeSet::new(),
        }
    }
}
impl GenConfig {
    /// The case of a seed.
    pub fn generate(&self, seed: u64) -> Case {
        let mut draw = Draw::new(seed);
        let is_random = draw.chance(self.random_schema_weight);
        let schema = if is_random { random::schema(self, &mut draw) } else { schemas::get(draw.pick(&self.schemas)) };
        // These draw on their own, so that the cases of other properties stay the same.
        let mut own = Draw::new(!seed);
        let mut schema = schema;
        let nodes = requirements::nodes(self, &mut schema, &mut own);
        let world = world::generate(self, &schema, &mut draw);
        let (resolvers, data) = behaviours::generate(self, &schema, &world, &mut draw);
        let (operation, variables) = operation::generate(self, &schema, &mut draw);
        let checkers = Vec::new();
        let is_by_reference = own.chance(self.reference_weight);
        let events = Vec::new();
        let mut case =
            Case { schema, world, resolvers, nodes, checkers, data, is_by_reference, events, operation, variables };
        requirements::generate(self, &mut case, &mut own);
        if own.chance(self.subscription_weight) {
            subscription::subscribe(self, &mut case, &mut own);
        }
        exclusion::limit_repetition(&mut case);
        for (feature, correct) in exclusion::CORRECTIONS {
            if self.excluded.contains(*feature) {
                correct(&mut case);
            }
        }
        case
    }
}

/// Values that a client could send for some variables. With [`GenConfig::wrong_variable_weight`] they need not fit.
/// Nothing is excluded.
pub fn variables(config: &GenConfig, schema: &SchemaSpec, definitions: &[InputSpec], draw: &mut Draw) -> JsonMap {
    let mut variables = JsonMap::new();
    for definition in definitions {
        let value = values::json(config, schema, &definition.ty, 3, draw);
        if !draw.chance(0.15) {
            variables.insert(definition.name.clone(), value);
        }
    }
    variables
}

/// The strategy for cases.
#[derive(Debug, Clone)]
pub struct Cases(pub GenConfig);
impl Strategy for Cases {
    type Tree = CaseTree;
    type Value = Case;
    fn new_tree(&self, runner: &mut TestRunner) -> NewTree<Self> {
        Ok(CaseTree(Shrinker::new(self.0.generate(runner.rng().next_u64()))))
    }
}
/// A case and the way to smaller ones.
pub struct CaseTree(Shrinker);
impl ValueTree for CaseTree {
    type Value = Case;
    fn current(&self) -> Case {
        self.0.current().clone()
    }
    fn simplify(&mut self) -> bool {
        self.0.simplify()
    }
    fn complicate(&mut self) -> bool {
        self.0.complicate()
    }
}

#[cfg(test)]
mod tests;
