//! How the resolvers and the objects of a case behave.
use super::{values, Draw, GenConfig};
use crate::case::{
    is_root, Behaviour, DataSpec, Requirement, ResolverSpec, SchemaSpec, Timing, TypeRef, World, WorldValue,
};

/// Resolvers for some fields, and faults and waiting times for resolvers and plain data.
pub fn generate(
    config: &GenConfig,
    schema: &SchemaSpec,
    world: &World,
    draw: &mut Draw,
) -> (Vec<ResolverSpec>, Vec<DataSpec>) {
    let (mut resolvers, mut data) = (Vec::new(), Vec::new());
    for type_name in schema.objects() {
        let is_root = is_root(type_name);
        for field in schema.fields(type_name) {
            // Only a resolver sees arguments.
            let weight = if field.arguments.is_empty() { config.undeclared_field_resolver_weight } else { 0.8 };
            if draw.chance(weight) || is_root {
                let is_text = matches!(field.ty.nullable(), TypeRef::Named(name) if name == "String" || name == "ID");
                let digest_weight = if field.arguments.is_empty() { 0.1 } else { 0.8 };
                let is_digest = draw.chance(digest_weight) && is_text;
                let plain = if is_digest { Behaviour::Digest } else { Behaviour::World };
                let result = fault(config, schema, world, &field.ty, draw).unwrap_or(plain);
                let timing = timing(config, draw);
                if result != Behaviour::World || !timing.is_ready() || !is_root {
                    let coordinate = format!("{type_name}.{}", field.name);
                    resolvers.push(ResolverSpec {
                        coordinate,
                        result,
                        timing,
                        requires: Requirement::default(),
                        is_batching: false,
                        is_selective: false,
                    });
                }
                continue;
            }
            for object in world.objects.iter().filter(|object| object.id.type_name == type_name) {
                let result = fault(config, schema, world, &field.ty, draw).unwrap_or(Behaviour::World);
                let timing = timing(config, draw);
                if result != Behaviour::World || !timing.is_ready() {
                    data.push(DataSpec { object: object.id.clone(), field: field.name.clone(), result, timing });
                }
            }
        }
    }
    (resolvers, data)
}

/// What can go wrong with a field of this type.
pub(super) fn fault(
    config: &GenConfig,
    schema: &SchemaSpec,
    world: &World,
    ty: &TypeRef,
    draw: &mut Draw,
) -> Option<Behaviour> {
    if draw.chance(config.resolver_exception_weight) {
        return Some(Behaviour::Fail(format!("failure {}", draw.below(100))));
    }
    let is_wrong = draw.chance(config.wrong_kind_weight);
    if !draw.chance(config.null_non_nullable_weight) && !is_wrong {
        return None;
    }
    // A null for the whole value, or for an item at a random depth.
    let (mut ty, mut indexes) = (ty.nullable(), Vec::new());
    while let TypeRef::List(item) = ty {
        if draw.chance(0.3) {
            break;
        }
        indexes.push(draw.below(3));
        ty = item.nullable();
    }
    if is_wrong {
        let is_abstract = matches!(ty, TypeRef::Named(name) if schema.is_composite(name) && !schema.is_object(name));
        let is_list = matches!(ty, TypeRef::List(_));
        if matches!(ty, TypeRef::Named(name) if schema.is_object(name)) {
            return None;
        }
        let value = if (is_abstract || is_list) && draw.chance(0.6) {
            WorldValue::Object(draw.pick(&world.objects).id.clone())
        } else {
            WorldValue::Scalar(values::wrong(draw))
        };
        return Some(Behaviour::Raw { at: indexes, value });
    }
    Some(if indexes.is_empty() { Behaviour::Null } else { Behaviour::NullItem(indexes) })
}

pub(super) fn timing(config: &GenConfig, draw: &mut Draw) -> Timing {
    let (is_later, is_yield, amount) = (draw.chance(config.latency_weight), draw.chance(0.5), draw.below(5) as u8 + 1);
    match (is_later, is_yield) {
        (false, _) => Timing::Ready,
        (true, true) => Timing::Yields(amount),
        (true, false) => Timing::Ticks(amount),
    }
}
