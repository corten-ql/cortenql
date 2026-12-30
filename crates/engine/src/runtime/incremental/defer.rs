//! How `@defer` splits a selection set into parts that are delivered at different times.
//!
//! A [`Defer`] is one active directive, and a [`DeferUsage`] is the directive with the usages around it. Usages
//! belong to the document. A [`DeliveryGroup`] is a usage at one path of the response, which is what the client
//! is told about as `pending` and `completed`. [`ExecutionPlan`] sorts the collected fields of a selection set
//! into those of the current group and those of new groups.
//!
//! The section numbers are those of the incremental delivery proposal for the GraphQL specification.

use std::hash::{Hash, Hasher};
use std::sync::{Arc, Mutex};

use apollo_compiler::ast::Directive;
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::Node;

use crate::api::result_path::ResultPath;
use crate::runtime::execution::collect_fields::{CollectedFields, FieldDetails};

/// An active `@defer` with the value of its label. Two directives are never equal, even if they
/// are written the same way.
#[derive(Debug, Clone)]
pub struct Defer {
    /// The value of the `label` argument, if it is a string.
    pub label: Option<String>,
    /// The directive in the document, for the identity of this value.
    directive: Node<Directive>,
}
impl Defer {
    /// A `@defer` that is active, with the label that it resolved to.
    pub fn new(label: Option<String>, directive: Node<Directive>) -> Self {
        Self { label, directive }
    }
}
impl PartialEq for Defer {
    fn eq(&self, other: &Self) -> bool {
        self.label == other.label && self.directive.ptr_eq(&other.directive)
    }
}
impl Eq for Defer {}
impl Hash for Defer {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.label.hash(state);
        std::ptr::from_ref::<Directive>(&self.directive).hash(state);
    }
}

/// A `@defer` that starts at one object of the query, and the usage around it.
///
/// Compared by identity. The same directive can start again at an object further down, if both spread its fragment.
/// Those are two usages, and each has its own part of the response.
#[derive(Debug)]
pub struct DeferUsage {
    /// The directive of this usage.
    pub defer: Defer,
    /// The usage that this one is nested in, if any.
    pub parent: Option<Arc<DeferUsage>>,
}
impl PartialEq for DeferUsage {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl Eq for DeferUsage {}
impl Hash for DeferUsage {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(self, state);
    }
}
impl DeferUsage {
    /// A usage of `defer` inside `parent`.
    pub fn new(defer: Defer, parent: Option<Arc<DeferUsage>>) -> Arc<Self> {
        Arc::new(Self { defer, parent })
    }
    /// The usages around this one, the innermost first.
    fn ancestors(&self) -> impl Iterator<Item = &Arc<Self>> {
        std::iter::successors(self.parent.as_ref(), |usage| usage.parent.as_ref())
    }
}

/// A set of usages, in the order in which they were added.
pub type DeferUsageSet = IndexSet<Arc<DeferUsage>>;

/// What a `@defer` delivers at one place in the response. In a list, each item has its own group.
/// Groups are compared by identity.
#[derive(Debug)]
pub struct DeliveryGroup {
    /// Where in the response the deferred fragment is.
    pub path: ResultPath,
    /// The label of the `@defer`, which the client gets with the pending entry.
    pub label: Option<String>,
    /// The group of the usage around this one, if that is deferred too.
    pub parent: Option<Arc<DeliveryGroup>>,
}
impl PartialEq for DeliveryGroup {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}
impl Eq for DeliveryGroup {}
impl Hash for DeliveryGroup {
    fn hash<H: Hasher>(&self, state: &mut H) {
        std::ptr::hash(self, state);
    }
}

/// A set of groups, in the order in which they were added.
pub type DeliveryGroups = IndexSet<Arc<DeliveryGroup>>;

/// The groups of the usages in scope (6.5.1). Cheap to clone.
pub type DeferMap = Arc<IndexMap<Arc<DeferUsage>, Arc<DeliveryGroup>>>;

/// A map that also has groups at `path` for the new usages (6.5.1).
///
/// The parent of a new group is the group of the parent usage, if the map has one. Returns `current` itself if there
/// are no new usages.
pub fn new_defer_map(new_usages: &[Arc<DeferUsage>], path: &ResultPath, current: &DeferMap) -> DeferMap {
    if new_usages.is_empty() {
        return current.clone();
    }
    let mut groups = (**current).clone();
    for usage in new_usages {
        let parent = usage.parent.as_ref().and_then(|parent| groups.get(parent)).cloned();
        let group = DeliveryGroup { path: path.clone(), label: usage.defer.label.clone(), parent };
        groups.insert(usage.clone(), Arc::new(group));
    }
    Arc::new(groups)
}

/// The usages that a response key belongs to (6.4.5). It is empty if one of the fields is not
/// deferred. A usage inside another one of the set is left out, as the outer one delivers the field.
pub fn filtered_defer_usages(fields: &[FieldDetails]) -> DeferUsageSet {
    let usages: Option<DeferUsageSet> = fields.iter().map(|field| field.defer_usage.clone()).collect();
    let usages = usages.unwrap_or_default();
    let is_outermost = |usage: &&Arc<DeferUsage>| !usage.ancestors().any(|ancestor| usages.contains(ancestor));
    usages.iter().filter(is_outermost).cloned().collect()
}

/// The fields that belong to the same `@defer` usages.
pub struct DeferredFields {
    /// The usages.
    pub usages: DeferUsageSet,
    /// The fields.
    pub fields: CollectedFields,
}

/// Which fields belong to the current group, and which to others (6.4.5).
#[derive(Default)]
pub struct ExecutionPlan {
    /// The fields of the current group.
    pub fields: CollectedFields,
    /// No two entries have the same usages.
    pub new_groups: Vec<DeferredFields>,
}
impl ExecutionPlan {
    /// Sorts the collected fields by the usages that they belong to.
    ///
    /// Fields that belong to exactly the parent's usages are in the current group. The others are grouped by their
    /// set of usages, in the order of their first field.
    pub fn new(collected: &CollectedFields, parent_usages: &DeferUsageSet) -> Self {
        let mut plan = Self::default();
        for (key, field) in collected {
            let usages = filtered_defer_usages(&field.occurrences);
            let group = if usages == *parent_usages {
                &mut plan.fields
            } else {
                let known = plan.new_groups.iter().position(|group| group.usages == usages);
                let index = known.unwrap_or_else(|| {
                    plan.new_groups.push(DeferredFields { usages, fields: CollectedFields::default() });
                    plan.new_groups.len() - 1
                });
                &mut plan.new_groups[index].fields
            };
            group.insert(key.clone(), field.clone());
        }
        plan
    }
}

/// Gives each group an id for the response (6.4.7).
#[derive(Default)]
pub struct GroupIds {
    groups: Mutex<DeliveryGroups>,
}
impl GroupIds {
    /// The id of the group, which is given out on first use.
    ///
    /// Ids are the numbers 0, 1, 2 and so on as strings, in the order in which groups are first seen.
    pub fn ensure(&self, group: &Arc<DeliveryGroup>) -> String {
        self.groups.lock().unwrap().insert_full(group.clone()).0.to_string()
    }
}
