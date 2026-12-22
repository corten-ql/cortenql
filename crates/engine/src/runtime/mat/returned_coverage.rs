//! Finds out which fields the data of a resolver contains.
//!
//! A resolver may return more than it was asked for. `FieldMat` and `NodeMat` use a `CoverageFinder` to add
//! that to the coverage of their results, so that a later read does not run the resolver again.
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use apollo_compiler::ast::FieldDefinition;
use apollo_compiler::collections::IndexMap;
use apollo_compiler::{Name, Schema};
use futures_util::future::{BoxFuture, FutureExt};

use super::{Fields, FilterResult, KeyTree, KeyTreeFilter, OutputFilter};
use crate::api::engine_object_data::EngineObjectData;
use crate::api::engine_schema::EngineSchema;
use crate::api::engine_value::EngineValue;
use crate::api::materialized_field_value_reader::MaterializedFieldValueReader;
use crate::api::resolution_policy::ResolutionPolicy;
use crate::api::JsonMap;
use crate::runtime::execution::object_engine_result::Key;
use crate::runtime::object_data::lazy::{as_object_data, LazyEngineObjectData};
use crate::runtime::select::is_composite;
use crate::runtime::value::Outcome;

/// An object as a resolver returned it.
type ObjectData = Arc<dyn EngineObjectData>;

/// The fields that the data of a resolver contains, so that later reads can use them.
///
/// The data only has the names of its fields. The aliases and arguments come from `selections`, which
/// is what the resolver was asked for.
pub struct CoverageFinder {
    /// The schema in which the types of the returned objects and their fields are looked up.
    pub schema: EngineSchema,
    /// What the resolver was asked for.
    pub selections: KeyTree,
    /// Keeps the fields that the resolver is responsible for.
    pub filter: OutputFilter,
    /// Reads the values of fields, to look into the objects below.
    pub reader: Arc<dyn MaterializedFieldValueReader>,
    /// How the fields of the data are resolved.
    pub policy: ResolutionPolicy,
}

impl CoverageFinder {
    /// The fields that `data` and the objects below it contain. `None` is null, which covers everything that
    /// was asked for and the filter keeps. This reads through all of the data.
    pub async fn find(&self, data: Option<&ObjectData>) -> Outcome<KeyTree> {
        let coverage = self.object(data, &self.selections, true, self.policy).await?;
        Ok(coverage.to_key_tree(&mut HashMap::new()).without_empty_type_branches())
    }

    fn schema(&self) -> &Schema {
        self.schema.schema()
    }

    /// What one object contains.
    ///
    /// Nothing is looked up in an object whose type is unknown, in one that goes back from parent managed to
    /// standard, or in a root field that is not resolved yet. A node reference only has its ID.
    fn object<'a>(
        &'a self,
        data: Option<&'a ObjectData>,
        selections: &'a KeyTree,
        is_root: bool,
        inherited: ResolutionPolicy,
    ) -> BoxFuture<'a, Outcome<Coverage>> {
        async move {
            let Some(data) = data else { return Ok(self.absent(selections, is_root, inherited)) };
            let policy = if is_root { inherited } else { self.reader.resolution_policy(&**data, inherited) };
            let Some(object_type) = self.schema().get_object(&data.object_type().name) else {
                return Ok(Coverage::without_children());
            };
            let object_type = &object_type.name;
            let is_reset = inherited == ResolutionPolicy::ParentManaged && policy == ResolutionPolicy::Standard;
            if !is_root && is_reset {
                return Ok(Coverage::observed(object_type, IndexMap::default()));
            }
            match LazyEngineObjectData::of(data) {
                None => self.fields(data, object_type, selections, is_root, policy).await,
                Some(LazyEngineObjectData::Node(_)) => self.node_reference(object_type, selections, is_root, policy),
                // It must be resolved before its fields can be read.
                Some(LazyEngineObjectData::RootField(_)) => Ok(Coverage::observed(object_type, IndexMap::default())),
            }
        }
        .boxed()
    }

    /// What an object with data contains: each field that it has and the filter keeps, and for composite fields
    /// what their values contain.
    ///
    /// A field that the schema does not have is ignored. A field that cannot be read is covered like null, unlike
    /// upstream, where its failure is one of the whole object. A field that was selected with several different
    /// arguments is not covered, because the value does not tell which arguments it is for.
    async fn fields(
        &self,
        data: &ObjectData,
        object_type: &Name,
        selections: &KeyTree,
        is_root: bool,
        policy: ResolutionPolicy,
    ) -> Outcome<Coverage> {
        let filter = self.filter.with_policy(policy);
        let mut returned = IndexMap::default();
        let mut seen = HashSet::new();
        for name in data.fetch_selections().await? {
            let Some(definition) = self.schema().get_object(object_type).and_then(|object| object.fields.get(&*name))
            else {
                continue;
            };
            if !seen.insert(name) {
                continue;
            }
            let output_type = self.schema().types.get(definition.ty.inner_named_type());
            let can_recurse = output_type.is_some_and(is_composite);
            // Aliases with the same value are done together, with all of their selections.
            let mut by_value: Vec<(EngineValue, Vec<(Key, KeyTree)>)> = Vec::new();
            for (key, below) in selections_for(definition, selections.keys_by_type().get(object_type)) {
                match filter.apply(object_type, &key, is_root) {
                    FilterResult::Drop => {}
                    FilterResult::KeepAndRecurse if can_recurse => {
                        let read = self.reader.read_for_coverage(&**data, key.name(), key.response_key()).await;
                        let Ok(read) = read else {
                            // Whoever reads the field gets the failure. The other fields are fine.
                            returned.insert(key, self.absent(&below, false, policy));
                            continue;
                        };
                        let Some(read) = read.filter(|read| !read.field_is_missing) else { continue };
                        match by_value.iter_mut().find(|(value, _)| is_same(value, &read.value)) {
                            Some((_, keys)) => keys.push((key, below)),
                            None => by_value.push((read.value, vec![(key, below)])),
                        }
                    }
                    _ => {
                        returned.insert(key, Coverage::without_children());
                    }
                }
            }
            for (value, keys) in by_value {
                let selections = keys.iter().fold(KeyTree::empty(), |all, (_, below)| all.plus(below));
                let coverage = self.value(&value, &selections, policy).await?;
                returned.extend(keys.into_iter().map(|(key, _)| (key, coverage.clone())));
            }
        }
        Ok(Coverage::observed(object_type, returned))
    }

    /// Only the ID is known.
    fn node_reference(
        &self,
        object_type: &Name,
        selections: &KeyTree,
        is_root: bool,
        policy: ResolutionPolicy,
    ) -> Outcome<Coverage> {
        let filter = self.filter.with_policy(policy);
        let id = self.schema().get_object(object_type).and_then(|object| object.fields.get("id"));
        let keys = id.map(|id| selections_for(id, selections.keys_by_type().get(object_type))).unwrap_or_default();
        let keys = keys.into_iter().filter(|(key, _)| filter.apply(object_type, key, is_root) != FilterResult::Drop);
        Ok(Coverage::observed(object_type, keys.map(|(key, _)| (key, Coverage::without_children())).collect()))
    }

    /// What the value of a composite field contains. For a list, only what all of its objects have.
    async fn value(&self, value: &EngineValue, selections: &KeyTree, policy: ResolutionPolicy) -> Outcome<Coverage> {
        match value {
            EngineValue::Null => Ok(self.absent(selections, false, policy)),
            EngineValue::List(_) => {
                let mut coverage = self.absent(selections, false, policy);
                // A field is only covered if all items have it.
                let mut to_visit = vec![value];
                while let Some(value) = to_visit.pop() {
                    if let EngineValue::List(items) = value {
                        to_visit.extend(items.iter().rev());
                        continue;
                    }
                    let Some(data) = as_object_data(value) else { continue };
                    if self.schema().get_object(&data.object_type().name).is_some() {
                        let item = self.object(Some(&data), selections, false, policy).await?;
                        coverage = coverage.merge(&item, &mut HashMap::new());
                    }
                }
                Ok(coverage)
            }
            value => match as_object_data(value) {
                Some(data) => self.object(Some(&data), selections, false, policy).await,
                None => Ok(Coverage::without_children()),
            },
        }
    }

    /// Everything that was asked for is covered, because there is nothing to read.
    fn absent(&self, selections: &KeyTree, is_root: bool, policy: ResolutionPolicy) -> Coverage {
        let filter = self.filter.with_policy(policy);
        let within =
            |object_type: &Name, key: &Key, top_level: bool| filter.apply(object_type, key, is_root && top_level);
        Coverage::absent(selections.filter(&within).without_empty_type_branches())
    }
}

/// The selections of a field that was returned. A value does not tell for which arguments it is, so
/// there are none if the field was selected with different ones.
fn selections_for(definition: &FieldDefinition, selections: Option<&Arc<Fields>>) -> Vec<(Key, KeyTree)> {
    let selected = selections.into_iter().flat_map(|fields| fields.iter());
    let selected: Vec<_> = selected.filter(|(key, _)| *key.name() == definition.name).collect();
    match selected.first() {
        // It was not asked for.
        None if definition.arguments.is_empty() => {
            vec![(Key::new(definition.name.clone(), None, JsonMap::new()), KeyTree::empty())]
        }
        Some((first, _)) if selected.iter().all(|(key, _)| key.arguments() == first.arguments()) => {
            selected.into_iter().map(|(key, below)| (key.clone(), below.clone())).collect()
        }
        _ => Vec::new(),
    }
}

/// Whether both are the same value in memory.
fn is_same(a: &EngineValue, b: &EngineValue) -> bool {
    match (a, b) {
        (EngineValue::List(a), EngineValue::List(b)) => Arc::ptr_eq(a, b),
        (a, b) => a == b,
    }
}

/// What was found in an object, or in all objects of a list. Cheap to clone.
#[derive(Clone)]
struct Coverage(Arc<Found>);
/// The content of a `Coverage`.
#[derive(Default)]
struct Found {
    /// A type without fields has no coverage. A type that is not here was not returned, so it does
    /// not limit the coverage.
    by_type: IndexMap<Name, IndexMap<Key, Coverage>>,
    /// Selections that count as covered because there was no object to read them from: the value was null, or
    /// no object of a list had the type.
    absent: KeyTree,
    /// The value is known, and nothing below it is covered. Merging with it gives it again.
    has_no_children: bool,
}
impl Coverage {
    /// A field whose value is there, without anything known below it.
    fn without_children() -> Self {
        Self(Arc::new(Found { has_no_children: true, ..Found::default() }))
    }
    /// A null value, which covers these selections.
    fn absent(selections: KeyTree) -> Self {
        Self(Arc::new(Found { absent: selections, ..Found::default() }))
    }
    /// An object of this type with these fields.
    fn observed(object_type: &Name, fields: IndexMap<Key, Coverage>) -> Self {
        let by_type = IndexMap::from_iter([(object_type.clone(), fields)]);
        Self(Arc::new(Found { by_type, ..Found::default() }))
    }

    /// What both have. A type that only one of them has is taken as it is, and the absent selections of both
    /// are added. The memo is for parts that occur more than once.
    fn merge(&self, other: &Self, memo: &mut HashMap<(*const Found, *const Found), Self>) -> Self {
        if Arc::ptr_eq(&self.0, &other.0) {
            return self.clone();
        }
        if self.0.has_no_children || other.0.has_no_children {
            return Self::without_children();
        }
        let key = (Arc::as_ptr(&self.0), Arc::as_ptr(&other.0));
        if let Some(merged) = memo.get(&key) {
            return merged.clone();
        }
        let mut by_type = self.0.by_type.clone();
        for (object_type, right) in &other.0.by_type {
            let merged = match by_type.get(object_type) {
                None => right.clone(),
                Some(left) => {
                    let both = left.iter().filter_map(|(key, left)| Some((key, left, right.get(key)?)));
                    both.map(|(key, left, right)| (key.clone(), left.merge(right, memo))).collect()
                }
            };
            by_type.insert(object_type.clone(), merged);
        }
        let absent = self.0.absent.plus(&other.0.absent);
        let merged = Self(Arc::new(Found { by_type, absent, has_no_children: false }));
        memo.insert(key, merged.clone());
        merged
    }

    /// The coverage as a key tree: the absent selections, replaced by what was found for each type that was
    /// seen.
    fn to_key_tree(&self, memo: &mut HashMap<*const Found, KeyTree>) -> KeyTree {
        if let Some(tree) = memo.get(&Arc::as_ptr(&self.0)) {
            return tree.clone();
        }
        let mut by_type: IndexMap<Name, Fields> =
            self.0.absent.keys_by_type().iter().map(|(name, fields)| (name.clone(), Fields::clone(fields))).collect();
        for (object_type, returned) in &self.0.by_type {
            let fields = returned.iter().map(|(key, below)| (key.clone(), below.to_key_tree(memo))).collect();
            by_type.insert(object_type.clone(), fields);
        }
        let tree = KeyTree::new(by_type);
        memo.insert(Arc::as_ptr(&self.0), tree.clone());
        tree
    }
}
