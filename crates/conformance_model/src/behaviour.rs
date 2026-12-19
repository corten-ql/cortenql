//! What the behaviours of a case mean. The oracle uses this to know the value of a field, and the adapter uses it
//! to play the resolver, so that there is one definition of the truth. The engine is not involved.
use serde_json::{Number, Value as JsonValue};

use crate::case::{Behaviour, Case, JsonMap, ObjectId, Timing, WorldValue, MUTATION, QUERY};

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

/// The text that a resolver with [`Behaviour::Digest`] gives: its coordinate and its arguments. It is readable, so
/// that a wrong argument can be seen in the response. The design has a hash here, which is needed once a digest
/// contains other digests.
fn digest(coordinate: &str, arguments: &JsonMap) -> String {
    format!("{coordinate}{}", canonical(&JsonValue::Object(arguments.clone())))
}

/// The value as text that does not depend on the order of keys or on how a number is written.
pub fn canonical(value: &JsonValue) -> String {
    fn sorted(value: &JsonValue) -> JsonValue {
        match value {
            JsonValue::Number(number) => JsonValue::Number(canonical_number(number)),
            JsonValue::Array(items) => items.iter().map(sorted).collect(),
            JsonValue::Object(fields) => {
                let mut fields: Vec<_> = fields.iter().map(|(name, value)| (name.clone(), sorted(value))).collect();
                fields.sort_by(|a, b| a.0.cmp(&b.0));
                JsonValue::Object(fields.into_iter().collect())
            }
            other => other.clone(),
        }
    }
    sorted(value).to_string()
}
/// `1.0` and `1` are the same number.
fn canonical_number(number: &Number) -> Number {
    match number.as_f64() {
        Some(float) if float.fract() == 0.0 && float.abs() < 1e15 => Number::from(float as i64),
        _ => number.clone(),
    }
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::canonical;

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
