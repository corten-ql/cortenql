//! How the composite types of a schema relate to each other. Types are identified by name.
//!
//! [`GraphQLTypeRelations`] answers which types may be spread in which, which object types an abstract type
//! can turn out to be, and whether one type is wider or narrower than another. The possible object types are
//! `MaskedSet`s, so the engine can narrow them cheaply while it collects fields.
use apollo_compiler::collections::{IndexMap, IndexSet};
use apollo_compiler::schema::{ComponentName, ExtendedType};
use apollo_compiler::{Name, Schema};
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

use crate::masked_set::MaskedSet;

/// How one type relates to another, as [`GraphQLTypeRelations::relation`] reports it for a pair `(a, b)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GraphQLTypeRelation {
    /// The same type.
    Same,
    /// `a` is an interface that `b` implements, or a union that has `b` as a member.
    WiderThan,
    /// `a` implements the interface `b`, or is a member of the union `b`.
    NarrowerThan,
    /// Related through a common type that is narrower than both.
    ///
    /// For why this is useful, see <https://spec.graphql.org/draft/#sec-Abstract-Spreads-in-Abstract-Scope>.
    Coparent,
    /// No relationship.
    None,
}

/// The relations between all composite types of one schema, looked up by type name.
///
/// Everything is computed up front, which takes less time than doing it per request
/// but might use a lot of memory for large schemas. Lookups fail with an `IllegalArgumentException`
/// for a name that is not an object, interface or union type of the schema.
#[derive(Debug, Clone)]
pub struct GraphQLTypeRelations {
    /// Every composite type to itself and the object and interface types below it.
    possible_types: Relation,
    /// Every composite type to the object types among its possible types.
    possible_object_types: IndexMap<Name, MaskedSet<Name>>,
    /// Every composite type to the types that may be spread in it, itself included.
    spreadable_types: Relation,
}

/// A set of related type names for each type name.
type Relation = IndexMap<Name, IndexSet<Name>>;

/// Records that `key` is related to `value`.
fn add(relation: &mut Relation, key: &Name, value: &Name) {
    relation.entry(key.clone()).or_default().insert(value.clone());
}

impl GraphQLTypeRelations {
    /// Computes the relations of every object, interface and union type of `schema`.
    ///
    /// Types are processed in name order, which fixes the order of the sets whatever the order of the schema.
    /// A union member or interface called `CORTENQL_IGNORE` is skipped.
    pub fn new(schema: &Schema) -> Self {
        let mut possible_types = Relation::default();
        let mut spreadable_types = Relation::default();
        let mut object_to_abstract_types = Relation::default();

        let mut types: Vec<_> = schema.types.iter().collect();
        types.sort_by_key(|(name, _)| *name);
        for (name, ty) in types {
            let related: &IndexSet<ComponentName> = match ty {
                ExtendedType::Object(t) => &t.implements_interfaces,
                ExtendedType::Interface(t) => &t.implements_interfaces,
                ExtendedType::Union(t) => &t.members,
                _ => continue,
            };
            // Every composite type can be spread in itself.
            add(&mut spreadable_types, name, name);
            add(&mut possible_types, name, name);
            for other in related.iter().map(|component| &component.name).filter(|name| *name != "CORTENQL_IGNORE") {
                let (object, abstract_type) = match ty {
                    ExtendedType::Object(_) => (name, other),
                    ExtendedType::Union(_) => (other, name),
                    // Interfaces are only related by the objects that implement both, but may have none.
                    _ => {
                        add(&mut possible_types, other, name);
                        continue;
                    }
                };
                add(&mut possible_types, abstract_type, object);
                add(&mut spreadable_types, abstract_type, object);
                add(&mut spreadable_types, object, abstract_type);
                add(&mut object_to_abstract_types, object, abstract_type);
            }
        }
        // Abstract types that share an object can be spread in each other.
        for abstract_types in object_to_abstract_types.values() {
            for a in abstract_types {
                for b in abstract_types {
                    add(&mut spreadable_types, a, b);
                }
            }
        }
        let objects = |names: &IndexSet<Name>| {
            MaskedSet::new(names.iter().filter(|name| schema.get_object(name).is_some()).cloned())
        };
        let possible_object_types =
            possible_types.iter().map(|(name, possible)| (name.clone(), objects(possible))).collect();
        Self { possible_types, possible_object_types, spreadable_types }
    }

    /// The types that can be a type condition within a selection set of `parent_type`.
    pub fn spreadable_types(&self, parent_type: &str) -> Result<&IndexSet<Name>, Throwable> {
        lookup(&self.spreadable_types, parent_type)
    }

    /// Whether `fragment_type` may be spread in the scope of `parent_type`, as defined in
    /// <https://spec.graphql.org/draft/#sec-Fragment-Spread-Is-Possible.Formal-Specification>.
    ///
    /// This works in both directions between: a union and its members, an interface and the types that
    /// implement it, a type and itself, and two abstract types that share at least one object.
    pub fn is_spreadable(&self, parent_type: &str, fragment_type: &str) -> Result<bool, Throwable> {
        lookup(&self.spreadable_types, fragment_type)?;
        Ok(self.spreadable_types(parent_type)?.contains(fragment_type))
    }

    /// How `a` is related to `b`. Both must be composite types.
    pub fn relation_unwrapped(&self, a: &str, b: &str) -> Result<GraphQLTypeRelation, Throwable> {
        Ok(if a == b {
            GraphQLTypeRelation::Same
        } else if lookup(&self.possible_types, a)?.contains(b) {
            GraphQLTypeRelation::WiderThan
        } else if lookup(&self.possible_types, b)?.contains(a) {
            GraphQLTypeRelation::NarrowerThan
        } else if self.is_spreadable(a, b)? {
            // Spreadable but none of the above, so they must be coparents.
            GraphQLTypeRelation::Coparent
        } else {
            GraphQLTypeRelation::None
        })
    }

    /// Like [`Self::relation_unwrapped`], for any types. Scalars, enums and inputs only relate to themselves.
    /// Pass the innermost named types: upstream ignores list and non-null wrappers.
    pub fn relation(&self, a: &str, b: &str) -> Result<GraphQLTypeRelation, Throwable> {
        let is_composite = |name| self.possible_types.contains_key(name);
        if a == b {
            Ok(GraphQLTypeRelation::Same)
        } else if is_composite(a) && is_composite(b) {
            self.relation_unwrapped(a, b)
        } else {
            Ok(GraphQLTypeRelation::None)
        }
    }

    /// The object types that an instance of this composite type may have.
    pub fn possible_object_types(&self, type_name: &str) -> Result<&MaskedSet<Name>, Throwable> {
        lookup(&self.possible_object_types, type_name)
    }
}

/// The entry of `type_name`, or an `IllegalArgumentException` when the map has none.
fn lookup<'a, T>(map: &'a IndexMap<Name, T>, type_name: &str) -> Result<&'a T, Throwable> {
    map.get(type_name).ok_or_else(|| IllegalArgumentException(format!("Unknown type: {type_name}")).into())
}
