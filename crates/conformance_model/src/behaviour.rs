//! What the behaviours of a case mean. The oracle uses this to know the value of a field, and the adapter uses it
//! to play the resolver, so that there is one definition of the truth. The engine is not involved.
use serde_json::Value as JsonValue;

use crate::case::{Behaviour, Case, JsonMap, ObjectId, Timing, WorldValue, MUTATION, QUERY};
use crate::scalars::canonical;

/// What a field gives.
#[derive(Debug, Clone, PartialEq)]
pub enum Produced {
    /// A value, which need not conform to the schema.
    Value(WorldValue),
    /// A failure with a message.
    Failed(String),
}

impl Case {
    /// Whether a resolver gives the field, and not the data of its object.
    pub fn has_resolver(&self, type_name: &str, field: &str) -> bool {
        let is_root = type_name == QUERY || type_name == MUTATION;
        is_root || self.resolver(type_name, field).is_some()
    }
    fn resolver(&self, type_name: &str, field: &str) -> Option<(&Behaviour, Timing)> {
        let is_it = |coordinate: &str| coordinate.split_once('.') == Some((type_name, field));
        let spec = self.resolvers.iter().find(|resolver| is_it(&resolver.coordinate))?;
        Some((&spec.result, spec.timing))
    }
    /// What the resolver of the field gives for the arguments, and when.
    pub fn resolve(&self, type_name: &str, field: &str, arguments: &JsonMap) -> (Produced, Timing) {
        let (behaviour, timing) = self.resolver(type_name, field).unwrap_or((&Behaviour::World, Timing::Ready));
        let produced = match behaviour {
            Behaviour::Digest => {
                Produced::Value(WorldValue::Scalar(digest(&format!("{type_name}.{field}"), arguments).into()))
            }
            other => self.produce(other, self.world.first(type_name).map(|object| &object.id), field),
        };
        (produced, timing)
    }
    /// What an object gives for a field without resolver, and when.
    pub fn read(&self, object: &ObjectId, field: &str) -> (Produced, Timing) {
        let spec = self.data.iter().find(|data| data.object == *object && data.field == field);
        let (behaviour, timing) = spec.map_or((&Behaviour::World, Timing::Ready), |data| (&data.result, data.timing));
        (self.produce(behaviour, Some(object), field), timing)
    }
    fn produce(&self, behaviour: &Behaviour, object: Option<&ObjectId>, field: &str) -> Produced {
        let world = || {
            let value = object.and_then(|id| self.world.object(id)).and_then(|object| object.fields.get(field));
            value.cloned().unwrap_or(WorldValue::Null)
        };
        Produced::Value(match behaviour {
            // Plain data does not see arguments. A valid case does not ask it for a digest.
            Behaviour::World | Behaviour::Digest => world(),
            Behaviour::Null => WorldValue::Null,
            Behaviour::NullItem(indexes) => {
                let mut value = world();
                if let Some(item) = item_mut(&mut value, indexes) {
                    *item = WorldValue::Null;
                }
                value
            }
            Behaviour::Raw { at, value } => {
                let mut whole = world();
                if let Some(item) = item_mut(&mut whole, at) {
                    *item = value.clone();
                }
                whole
            }
            Behaviour::Fail(message) => return Produced::Failed(message.clone()),
        })
    }
}
fn item_mut<'a>(value: &'a mut WorldValue, indexes: &[usize]) -> Option<&'a mut WorldValue> {
    match (indexes, value) {
        ([], value) => Some(value),
        ([first, rest @ ..], WorldValue::List(items)) => item_mut(items.get_mut(*first)?, rest),
        _ => None,
    }
}

/// The text that a resolver with [`Behaviour::Digest`] gives: its coordinate and a hash of its arguments. The
/// comparison of calls shows the arguments themselves.
fn digest(coordinate: &str, arguments: &JsonMap) -> String {
    use sha2::{Digest as _, Sha256};
    let hash = Sha256::digest(format!("{coordinate}{}", canonical(&JsonValue::Object(arguments.clone()))));
    let hash: String = hash.iter().take(8).map(|byte| format!("{byte:02x}")).collect();
    format!("{coordinate}#{hash}")
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value as JsonValue};

    use super::{canonical, digest};

    /// The Kotlin side of oracle D has to give the same.
    #[test]
    fn digests_are_fixed() {
        let digest = |coordinate, arguments: JsonValue| digest(coordinate, arguments.as_object().unwrap());
        assert_eq!("Query.x#b40114098054b3f0", digest("Query.x", json!({})));
        assert_eq!("Query.x#5e267563b759553d", digest("Query.x", json!({"b": 1.50, "a": ["é", null, true]})));
        assert_eq!("Foo.bar#b6b1956a18f1169e", digest("Foo.bar", json!({"a": {"z": 1e3, "y": "\"\n"}})));
    }

    #[test]
    fn canonical_text_ignores_key_order_and_number_format() {
        let a = json!({"b": [1.0, 2.5], "a": {"y": null, "x": -0.0}});
        let b = json!({"a": {"x": 0, "y": null}, "b": [1, 2.5]});
        assert_eq!(canonical(&a), canonical(&b));
        assert_eq!(r#"{"a":{"x":0,"y":null},"b":[1,2.5]}"#, canonical(&a));
        assert_ne!(canonical(&json!({"a": null})), canonical(&json!({})));
        assert_ne!(canonical(&json!([1])), canonical(&json!(["1"])));
    }
}
