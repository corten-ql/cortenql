//! The objects of a case.
use super::{values, Draw, GenConfig};
use crate::case::{is_root, ObjectId, SchemaSpec, TypeRef, World, WorldObject, WorldValue};

/// Up to three objects of each type, which refer to each other at random, so that there are cycles.
pub fn generate(config: &GenConfig, schema: &SchemaSpec, draw: &mut Draw) -> World {
    let mut ids = Vec::new();
    for name in schema.objects() {
        if is_root(name) {
            ids.push(ObjectId::root(name));
        } else {
            let count = draw.range((1, 3));
            ids.extend((1..=count).map(|number| ObjectId::new(name, &number.to_string())));
        }
    }
    let objects = ids.iter().map(|id| {
        let fields = schema.fields(&id.type_name).iter();
        let fields = fields.map(|field| (field.name.clone(), value(config, schema, &ids, &field.ty, draw)));
        WorldObject { id: id.clone(), fields: fields.collect() }
    });
    World { objects: objects.collect() }
}

pub(super) fn value(
    config: &GenConfig,
    schema: &SchemaSpec,
    ids: &[ObjectId],
    ty: &TypeRef,
    draw: &mut Draw,
) -> WorldValue {
    if !ty.is_non_null() && draw.chance(config.implicit_null_value_weight) {
        return WorldValue::Null;
    }
    match ty.nullable() {
        TypeRef::List(item) => {
            let size = draw.range((0, 3));
            WorldValue::List((0..size).map(|_| value(config, schema, ids, item, draw)).collect())
        }
        ty if schema.is_composite(ty.name()) => {
            let possible: Vec<_> = ids.iter().filter(|id| schema.is_possible(ty.name(), &id.type_name)).collect();
            WorldValue::Object((*draw.pick(&possible)).clone())
        }
        ty => WorldValue::Scalar(values::leaf(schema, ty.name(), draw)),
    }
}
