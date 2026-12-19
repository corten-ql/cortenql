//! Values for inputs, and scalars for the world.
use serde_json::{json, Value as JsonValue};

use super::{Draw, GenConfig};
use crate::case::{InputSpec, InputValue, SchemaSpec, TypeKind, TypeRef};

const INTS: [i32; 7] = [0, 1, 2, 7, -1, i32::MAX, i32::MIN];
const FLOATS: [f64; 5] = [0.5, -1.25, 3.0, 1.0e10, 123.456];
const STRINGS: [&str; 6] = ["", "a", "b c", "x\"y\\z", "line\nbreak", "é"];

/// A scalar or an enum value that a field can give.
pub fn leaf(schema: &SchemaSpec, name: &str, draw: &mut Draw) -> JsonValue {
    match (name, schema.get(name)) {
        ("Int", _) => json!(draw.pick(&INTS)),
        ("Float", _) => json!(draw.pick(&FLOATS)),
        ("String", _) => json!(draw.pick(&STRINGS)),
        ("ID", _) => json!(draw.pick(&["1", "2", "a b"])),
        ("Boolean", _) => json!(draw.chance(0.5)),
        (_, Some(TypeKind::Enum { values })) => json!(draw.pick(values)),
        _ => panic!("{name} is not a leaf"),
    }
}

/// Where a value is needed, so that a variable can take its place.
#[derive(Debug, Clone, Copy)]
pub struct Position<'a> {
    /// The type of the argument, field or item.
    pub ty: &'a TypeRef,
    /// Whether it has a default other than null.
    pub has_default: bool,
    /// Whether it is the field of a `@oneOf` input.
    pub is_one_of: bool,
}
impl<'a> Position<'a> {
    /// The position of an argument or a field.
    pub fn of(input: &'a InputSpec) -> Self {
        let has_default = input.default.as_ref().is_some_and(|value| *value != InputValue::Null);
        Self { ty: &input.ty, has_default, is_one_of: false }
    }
    /// The position of a literal or an item without default.
    pub fn plain(ty: &'a TypeRef) -> Self {
        Self { ty, has_default: false, is_one_of: false }
    }
}

/// A literal that fits the position. `variable` can give the name of a variable for any part of it.
pub fn literal(
    config: &GenConfig,
    schema: &SchemaSpec,
    position: Position<'_>,
    depth: usize,
    draw: &mut Draw,
    variable: &mut dyn FnMut(Position<'_>, &mut Draw) -> Option<String>,
) -> InputValue {
    if let Some(name) = variable(position, draw) {
        return InputValue::Variable(name);
    }
    let can_be_null = !position.ty.is_non_null() && !position.is_one_of;
    if can_be_null && draw.chance(config.explicit_null_value_weight) {
        return InputValue::Null;
    }
    let name = match position.ty.nullable() {
        TypeRef::List(item) => {
            // A single value counts as a list of one. It cannot be a variable or null, which would stand for the
            // whole list.
            if draw.chance(0.2) {
                let item = item.nullable().clone().non_null();
                return literal(config, schema, Position::plain(&item), depth, draw, &mut |_, _| None);
            }
            let size = draw.below(3);
            let items = (0..size).map(|_| literal(config, schema, Position::plain(item), depth, draw, variable));
            return InputValue::List(items.collect());
        }
        ty => ty.name(),
    };
    match schema.get(name) {
        Some(TypeKind::Enum { values }) => InputValue::Enum(draw.pick(values).clone()),
        Some(TypeKind::Input { one_of, fields }) => {
            let fields = chosen_fields(schema, *one_of, fields, depth, draw);
            let mut given = Vec::new();
            for field in fields {
                let position = Position { is_one_of: *one_of, ..Position::of(field) };
                let value = literal(config, schema, position, depth.saturating_sub(1), draw, variable);
                given.push((field.name.clone(), value));
            }
            InputValue::Object(given)
        }
        _ => match name {
            "Int" => InputValue::Int(*draw.pick(&INTS)),
            "Float" if draw.chance(0.3) => InputValue::Int(*draw.pick(&[0, 3])),
            "Float" => InputValue::Float(*draw.pick(&FLOATS)),
            "ID" if draw.chance(0.2) => InputValue::Int(7),
            "Boolean" => InputValue::Boolean(draw.chance(0.5)),
            _ => InputValue::String((*draw.pick(&STRINGS)).to_owned()),
        },
    }
}

/// A value that a client sends for a variable of this type.
pub fn json(config: &GenConfig, schema: &SchemaSpec, ty: &TypeRef, depth: usize, draw: &mut Draw) -> JsonValue {
    if !ty.is_non_null() && draw.chance(config.explicit_null_value_weight) {
        return JsonValue::Null;
    }
    let name = match ty.nullable() {
        TypeRef::List(item) => {
            if draw.chance(0.2) {
                return json(config, schema, &item.nullable().clone().non_null(), depth, draw);
            }
            return (0..draw.below(3)).map(|_| json(config, schema, item, depth, draw)).collect();
        }
        ty => ty.name(),
    };
    match schema.get(name) {
        Some(TypeKind::Input { one_of, fields }) => {
            let fields = chosen_fields(schema, *one_of, fields, depth, draw);
            let mut given = serde_json::Map::new();
            for field in fields {
                let ty = if *one_of { field.ty.clone().non_null() } else { field.ty.clone() };
                given.insert(field.name.clone(), json(config, schema, &ty, depth.saturating_sub(1), draw));
            }
            JsonValue::Object(given)
        }
        _ => leaf(schema, name, draw),
    }
}

/// The fields that get a value: for `@oneOf` one, and otherwise the required ones and some others. Fields that are
/// input objects stop at the depth.
fn chosen_fields<'a>(
    schema: &SchemaSpec,
    one_of: bool,
    fields: &'a [InputSpec],
    depth: usize,
    draw: &mut Draw,
) -> Vec<&'a InputSpec> {
    let is_flat = |field: &InputSpec| !matches!(schema.get(field.ty.name()), Some(TypeKind::Input { .. }));
    if one_of {
        let fields: Vec<_> = fields.iter().filter(|field| depth > 0 || is_flat(field)).collect();
        return vec![*draw.pick(&fields)];
    }
    let mut chosen = Vec::new();
    for field in fields {
        let is_required = field.ty.is_non_null() && field.default.is_none();
        let is_wanted = draw.chance(0.5);
        if is_required || is_wanted && (depth > 0 || is_flat(field)) {
            chosen.push(field);
        }
    }
    if chosen.len() > 1 && draw.chance(0.2) {
        chosen.reverse();
    }
    chosen
}
