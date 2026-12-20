//! Values for inputs, and scalars for the world.
use serde_json::{json, Value as JsonValue};

use super::{Draw, GenConfig};
use crate::case::{InputSpec, InputValue, SchemaSpec, TypeKind, TypeRef};

const INTS: [i32; 7] = [0, 1, 2, 7, -1, i32::MAX, i32::MIN];
const FLOATS: [f64; 5] = [0.5, -1.25, 3.0, 1.0e10, 123.456];
const STRINGS: [&str; 7] = ["", "a", "b c", "x\"y\\z", "line\nbreak", "é", "\u{1F600}"];
const BIG_INTEGERS: [&str; 5] =
    ["0", "-1", "9007199254740993", "-9223372036854775809", "123456789012345678901234567890"];
const BIG_DECIMALS: [&str; 6] =
    ["0", "-1.5", "0.1", "1.50", "123456789012345678901234567890", "0.12345678901234567890123"];
const DATES: [&str; 3] = ["2020-02-29", "1999-12-31", "0001-01-01"];
const DATE_TIMES: [&str; 4] =
    ["2020-01-01T10:00:00Z", "2020-01-01T10:00:00.5Z", "2020-12-31T23:59:59.123456+05:30", "1969-07-20T20:17:40-04:00"];
const TIMES: [&str; 3] = ["10:00:00Z", "23:59:59.123Z", "00:00:00-04:00"];
/// What clients and resolvers may give by mistake.
const WRONG: &[&str] = &[
    "true",
    "0",
    "1",
    "-1",
    "1.0",
    "1.5",
    "128",
    "32768",
    "2147483648",
    "-2147483649",
    "9223372036854775808",
    "1e400",
    "\"\"",
    "\"a\"",
    "\"1\"",
    "\"1.5\"",
    "\"true\"",
    "\"2020-01-01\"",
    "\"2021-02-29\"",
    "\"A\"",
    "\"NaN\"",
];

/// A scalar of another kind than expected, or out of range. It can still fit by chance.
pub fn wrong(draw: &mut Draw) -> JsonValue {
    serde_json::from_str(draw.pick(WRONG)).expect("these are JSON")
}
fn number(text: &str) -> JsonValue {
    serde_json::from_str(text).expect("it is a number")
}
/// A number of the scalar, which clients can also send as a string.
fn big(name: &str, draw: &mut Draw) -> Option<&'static str> {
    Some(match name {
        "Long" => draw.pick(&["0", "-1", "9007199254740993", "9223372036854775807", "-9223372036854775808"]),
        "Short" => draw.pick(&["0", "1", "32767", "-32768"]),
        "Byte" => draw.pick(&["0", "1", "127", "-128"]),
        "BigInteger" => draw.pick(&BIG_INTEGERS),
        "BigDecimal" => draw.pick(&BIG_DECIMALS),
        _ => return None,
    })
}
fn text(name: &str, draw: &mut Draw) -> Option<&'static str> {
    Some(match name {
        "Date" => draw.pick(&DATES),
        "DateTime" => draw.pick(&DATE_TIMES),
        "Time" => draw.pick(&TIMES),
        _ => return None,
    })
}

/// A scalar or an enum value that a field can give.
pub fn leaf(schema: &SchemaSpec, name: &str, draw: &mut Draw) -> JsonValue {
    match (name, schema.get(name)) {
        ("Int", _) => json!(draw.pick(&INTS)),
        ("Float", _) => json!(draw.pick(&FLOATS)),
        ("String", _) => json!(draw.pick(&STRINGS)),
        ("ID", _) => json!(draw.pick(&["1", "2", "a b"])),
        ("Boolean", _) => json!(draw.chance(0.5)),
        (_, Some(TypeKind::Enum { values })) => json!(draw.pick(values)),
        ("JSON", _) => {
            let parts =
                [json!(1), json!("a"), json!([1, null, {"b": 0.5}]), json!({"b": true, "a": [null]}), json!({})];
            draw.pick(&parts).clone()
        }
        _ => {
            let text = text(name, draw).map(JsonValue::from);
            text.or_else(|| big(name, draw).map(number)).unwrap_or_else(|| panic!("{name} is not a leaf"))
        }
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
            // whole list, and `[..]` would be the list itself.
            if draw.chance(0.2) && item.name() != "JSON" {
                let item = TypeRef::named(item.name()).non_null();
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
            "JSON" => json_literal(2, draw),
            "Date" | "DateTime" | "Time" => InputValue::String(text(name, draw).expect("it is one").to_owned()),
            "Long" | "Short" | "Byte" | "BigInteger" | "BigDecimal" => {
                let number = big(name, draw).expect("it is one").to_owned();
                let can_be_text = !matches!(name, "Short" | "Byte");
                if draw.chance(0.3) && can_be_text {
                    InputValue::String(number)
                } else {
                    InputValue::Number(number)
                }
            }
            _ => InputValue::String((*draw.pick(&STRINGS)).to_owned()),
        },
    }
}

fn json_literal(depth: usize, draw: &mut Draw) -> InputValue {
    match draw.below(if depth == 0 { 6 } else { 8 }) {
        0 => InputValue::Int(*draw.pick(&INTS)),
        1 => InputValue::Float(*draw.pick(&FLOATS)),
        2 => InputValue::String((*draw.pick(&STRINGS)).to_owned()),
        3 => InputValue::Boolean(draw.chance(0.5)),
        4 => InputValue::Enum("FOO".to_owned()),
        5 => InputValue::Number((*draw.pick(&BIG_INTEGERS)).to_owned()),
        6 => InputValue::List((0..draw.below(3)).map(|_| json_literal(depth - 1, draw)).collect()),
        _ => {
            let names = ["b", "a"].into_iter().take(draw.below(3));
            let fields = names.map(|name| (name.to_owned(), json_literal(depth - 1, draw)));
            InputValue::Object(fields.collect())
        }
    }
}

/// A value that a client sends for a variable of this type. With `wrong_variable_weight`, parts of it can be wrong.
pub fn json(config: &GenConfig, schema: &SchemaSpec, ty: &TypeRef, depth: usize, draw: &mut Draw) -> JsonValue {
    if draw.chance(config.wrong_variable_weight) {
        return match draw.below(8) {
            0 => JsonValue::Null,
            1 => json!([]),
            2 => json!({}),
            3 => json!([wrong(draw)]),
            4 => json!({"a": wrong(draw)}),
            _ => wrong(draw),
        };
    }
    if !ty.is_non_null() && draw.chance(config.explicit_null_value_weight) {
        return JsonValue::Null;
    }
    let name = match ty.nullable() {
        TypeRef::List(item) => {
            if draw.chance(0.2) && item.name() != "JSON" {
                return json(config, schema, &TypeRef::named(item.name()).non_null(), depth, draw);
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
            if *one_of && draw.chance(config.wrong_variable_weight) {
                given.values_mut().for_each(|value| *value = JsonValue::Null);
            }
            if draw.chance(config.wrong_variable_weight) {
                let first = given.keys().next().cloned();
                first.map(|name| given.remove(&name));
            }
            if draw.chance(config.wrong_variable_weight) {
                given.insert("unknown".to_owned(), json!(1));
            }
            if draw.chance(config.wrong_variable_weight) {
                let others = fields_of_input(schema, name).iter().filter(|field| !given.contains_key(&field.name));
                // Too many fields for `@oneOf`.
                let others: Vec<_> = others.map(|field| field.name.clone()).collect();
                given.extend(others.into_iter().map(|name| (name, JsonValue::Null)));
            }
            JsonValue::Object(given)
        }
        _ => {
            let value = leaf(schema, name, draw);
            let is_big = matches!(name, "Long" | "Short" | "Byte" | "BigInteger" | "BigDecimal");
            if is_big && draw.chance(0.3) {
                json!(value.to_string())
            } else {
                value
            }
        }
    }
}

fn fields_of_input<'a>(schema: &'a SchemaSpec, name: &str) -> &'a [InputSpec] {
    match schema.get(name) {
        Some(TypeKind::Input { fields, .. }) => fields,
        _ => &[],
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
