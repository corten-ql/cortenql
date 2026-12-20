//! Random schemas.
//!
//! They are valid by construction. Objects, interfaces and unions refer to each other freely, since data can have
//! cycles. An input object only requires ones that come before it, so that every input can be written down.
use std::collections::BTreeSet;

use super::values::{self, Position};
use super::{Draw, GenConfig};
use crate::case::{FieldSpec, InputSpec, SchemaSpec, TypeKind, TypeRef, TypeSpec, MUTATION, QUERY};
use crate::scalars;

struct Names {
    objects: Vec<String>,
    interfaces: Vec<String>,
    unions: Vec<String>,
    enums: Vec<String>,
}

/// A schema with up to a dozen types.
pub fn schema(config: &GenConfig, draw: &mut Draw) -> SchemaSpec {
    let mut names = |prefix: &str, (from, to)| -> Vec<String> {
        (0..draw.range((from, to))).map(|number| format!("{prefix}{number}")).collect()
    };
    let names = Names {
        objects: names("Obj", (1, 4)),
        interfaces: names("Face", (0, 3)),
        unions: names("Union", (0, 2)),
        enums: names("Enum", (0, 2)),
    };
    let mut schema = SchemaSpec { types: Vec::new() };
    for name in &names.enums {
        let values = ["A", "B", "C"].into_iter().take(draw.range((1, 3))).map(str::to_owned);
        schema.types.push(TypeSpec { name: name.clone(), kind: TypeKind::Enum { values: values.collect() } });
    }
    for number in 0..draw.below(4) {
        let kind = input_object(config, &schema, &format!("In{number}"), draw);
        schema.types.push(TypeSpec { name: format!("In{number}"), kind });
    }

    // Each interface with all that it implements, and all fields that this gives.
    let mut interfaces: Vec<(BTreeSet<usize>, Vec<FieldSpec>)> = Vec::new();
    for number in 0..names.interfaces.len() {
        let implemented = closure(&interfaces, (0..number).filter(|_| draw.chance(0.3)).collect());
        let own = fields(config, &schema, &names, &format!("i{number}"), draw);
        let fields = inherited(&interfaces, &implemented, &own);
        interfaces.push((implemented, fields));
    }
    let name_all = |all: &BTreeSet<usize>| all.iter().map(|index| names.interfaces[*index].clone()).collect();
    let mut types = Vec::new();
    for (number, name) in names.objects.iter().enumerate() {
        // Every interface has an object, so that it can have a value.
        let is_wanted = |index: &usize| draw.chance(0.4) || index % names.objects.len() == number;
        let implemented = closure(&interfaces, (0..interfaces.len()).filter(is_wanted).collect());
        let own = fields(config, &schema, &names, &format!("o{number}"), draw);
        let mut fields = inherited(&interfaces, &implemented, &own);
        for field in &mut fields {
            narrow(&names, &mut *field, &implemented, draw);
        }
        types.push(TypeSpec {
            name: name.clone(),
            kind: TypeKind::Object { implements: name_all(&implemented), fields },
        });
    }
    for (name, (implemented, fields)) in names.interfaces.iter().zip(&interfaces) {
        let kind = TypeKind::Interface { implements: name_all(implemented), fields: fields.clone() };
        types.push(TypeSpec { name: name.clone(), kind });
    }
    for name in &names.unions {
        let mut members: Vec<_> = names.objects.iter().filter(|_| draw.chance(0.5)).cloned().collect();
        if members.is_empty() {
            members.push(draw.pick(&names.objects).clone());
        }
        types.push(TypeSpec { name: name.clone(), kind: TypeKind::Union { members } });
    }
    for root in [QUERY, MUTATION] {
        if root == QUERY || draw.chance(0.6) {
            let mut fields = fields(config, &schema, &names, "q", draw);
            // Without a way to the other types they would not matter.
            let all: Vec<_> = [&names.objects, &names.interfaces, &names.unions].into_iter().flatten().collect();
            let ty = wrapped(TypeRef::named(draw.pick(&all)), draw);
            fields.push(FieldSpec { name: "root".to_owned(), arguments: Vec::new(), ty });
            types.push(TypeSpec { name: root.to_owned(), kind: TypeKind::Object { implements: Vec::new(), fields } });
        }
    }
    schema.types.extend(types);
    schema
}

/// The interfaces with all that they implement.
fn closure(interfaces: &[(BTreeSet<usize>, Vec<FieldSpec>)], chosen: BTreeSet<usize>) -> BTreeSet<usize> {
    let implied = chosen.iter().flat_map(|index| interfaces[*index].0.iter().copied());
    implied.chain(chosen.iter().copied()).collect()
}
fn inherited(
    interfaces: &[(BTreeSet<usize>, Vec<FieldSpec>)],
    implemented: &BTreeSet<usize>,
    own: &[FieldSpec],
) -> Vec<FieldSpec> {
    let mut fields: Vec<FieldSpec> = Vec::new();
    for field in implemented.iter().flat_map(|index| &interfaces[*index].1).chain(own) {
        if !fields.iter().any(|known| known.name == field.name) {
            fields.push(field.clone());
        }
    }
    fields
}
/// An object may promise more than its interfaces: no null, or an additional argument.
fn narrow(names: &Names, field: &mut FieldSpec, implemented: &BTreeSet<usize>, draw: &mut Draw) {
    let is_inherited = field.name.starts_with('i') && !implemented.is_empty() && !names.interfaces.is_empty();
    if is_inherited && draw.chance(0.2) {
        field.ty = field.ty.clone().non_null();
    }
    if is_inherited && draw.chance(0.1) {
        field.arguments.push(InputSpec { name: "more".to_owned(), ty: TypeRef::named("Int"), default: None });
    }
}

fn fields(config: &GenConfig, schema: &SchemaSpec, names: &Names, prefix: &str, draw: &mut Draw) -> Vec<FieldSpec> {
    let mut fields = Vec::new();
    for number in 0..draw.range((1, 4)) {
        let name = match draw.below(10) {
            0..=3 => {
                let composites = [&names.objects, &names.interfaces, &names.unions].into_iter().flatten();
                draw.pick(&composites.collect::<Vec<_>>()).to_string()
            }
            4 if !names.enums.is_empty() => draw.pick(&names.enums).clone(),
            _ => scalar(draw),
        };
        let mut arguments = Vec::new();
        for number in 0..if draw.chance(0.35) { draw.range((1, 3)) } else { 0 } {
            arguments.push(input(config, schema, &format!("a{number}"), None, draw));
        }
        let ty = wrapped(TypeRef::named(&name), draw);
        // Objects share some names, so that selections on them can conflict.
        let name = if prefix.starts_with('o') && draw.chance(0.5) {
            format!("f{number}")
        } else {
            format!("{prefix}{number}")
        };
        fields.push(FieldSpec { name, arguments, ty });
    }
    fields
}
fn scalar(draw: &mut Draw) -> String {
    let all = if draw.chance(0.6) { scalars::BUILT_IN } else { scalars::CORTENQL };
    (*draw.pick(all)).to_owned()
}
/// The type in up to three lists, with null allowed or not at each level.
fn wrapped(ty: TypeRef, draw: &mut Draw) -> TypeRef {
    let depth = *draw.pick(&[0, 0, 0, 0, 1, 1, 2, 3]);
    let mut ty = if draw.chance(0.3) { ty.non_null() } else { ty };
    for _ in 0..depth {
        ty = TypeRef::List(Box::new(ty));
        ty = if draw.chance(0.3) { ty.non_null() } else { ty };
    }
    ty
}

/// An argument, or a field of the input object with this name. `schema` has the input objects before it.
fn input(config: &GenConfig, schema: &SchemaSpec, name: &str, of: Option<&str>, draw: &mut Draw) -> InputSpec {
    let is_input = |ty: &&TypeSpec| matches!(ty.kind, TypeKind::Input { .. } | TypeKind::Enum { .. });
    let known: Vec<_> = schema.types.iter().filter(is_input).map(|ty| ty.name.as_str()).collect();
    let is_recursive = of.is_some() && draw.chance(0.15);
    let mut ty = match of {
        Some(own) if is_recursive => TypeRef::named(own),
        _ if draw.chance(0.4) && !known.is_empty() => TypeRef::named(draw.pick(&known)),
        _ => TypeRef::named(&scalar(draw)),
    };
    ty = wrapped(ty, draw);
    if is_recursive {
        ty = ty.nullable().clone();
    }
    let default = (draw.chance(0.3) && !is_recursive)
        .then(|| values::literal(config, schema, Position::plain(&ty), 0, draw, &mut |_, _| None));
    InputSpec { name: name.to_owned(), ty, default }
}
fn input_object(config: &GenConfig, schema: &SchemaSpec, name: &str, draw: &mut Draw) -> TypeKind {
    let one_of = draw.chance(0.3);
    let mut fields = Vec::new();
    for number in 0..draw.range((1, 4)) {
        let mut field = input(config, schema, ["a", "b", "c", "d"][number], Some(name), draw);
        if number == 0 && !scalars::is_scalar(field.ty.name()) {
            // Every input object has a field that ends the nesting, which `@oneOf` needs.
            field.ty = TypeRef::named("Int");
            field.default = None;
        }
        if one_of {
            field.ty = field.ty.nullable().clone();
            field.default = None;
        }
        fields.push(field);
    }
    TypeKind::Input { one_of, fields }
}
