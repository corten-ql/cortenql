//! Makes a subscription of a query, so that all that a query can select is also below the field of a subscription.
use super::{behaviours, world, Draw, GenConfig};
use crate::case::{
    Behaviour, Case, EventSpec, FieldSpec, ObjectId, OperationKind, OperationSpec, Requirement, ResolverSpec,
    Selection, TypeKind, TypeSpec, WorldObject, QUERY, SUBSCRIPTION,
};
use crate::shrink::repair;

/// Moves the first field of the query to the type `Subscription`, and gives it up to four events. A mutation and a query
/// without fields stay as they are.
pub fn subscribe(config: &GenConfig, case: &mut Case, draw: &mut Draw) {
    let query = case.operation.selected().filter(|operation| operation.kind == OperationKind::Query);
    let field = |selection: &Selection| match selection {
        Selection::Field(field) if field.name != "__typename" => Some(field.clone()),
        _ => None,
    };
    let Some((query, mut selected)) = query.and_then(|query| Some((query, query.selections.iter().find_map(field)?)))
    else {
        return;
    };
    // "The root selection set must contain exactly one field", also after `@skip`.
    selected.conditions.clear();
    let mut operation = query.clone();
    operation.kind = OperationKind::Subscription;
    let field = case.schema.field(QUERY, &selected.name).expect("the operation is valid").clone();
    operation.selections = vec![Selection::Field(selected)];
    let fragments = std::mem::take(&mut case.operation.fragments);
    case.operation = OperationSpec { operations: vec![operation], fragments, operation_name: None };

    let events: Vec<_> = (0..draw.below(5)).map(|_| event(config, case, &field, draw)).collect();
    let result = match draw.chance(config.resolver_exception_weight) {
        true => Behaviour::Fail("nobody to listen to".into()),
        false => Behaviour::World,
    };
    case.resolvers.push(ResolverSpec {
        coordinate: format!("{SUBSCRIPTION}.{}", field.name),
        result,
        timing: behaviours::timing(config, draw),
        requires: Requirement::default(),
        is_batching: false,
        is_selective: false,
    });
    if let Some(checker) = case.checker(&format!("{QUERY}.{}", field.name)) {
        let on = format!("{SUBSCRIPTION}.{}", field.name);
        case.checkers.push(crate::case::CheckerSpec { on, requires: Requirement::default(), ..checker.clone() });
    }
    let value = case.world.object(&ObjectId::root(QUERY)).expect("the case is valid").fields[&field.name].clone();
    let fields = [(field.name.clone(), value)].into();
    case.world.objects.push(WorldObject { id: ObjectId::root(SUBSCRIPTION), fields });
    let kind = TypeKind::Object { implements: Vec::new(), fields: vec![field] };
    case.schema.types.push(TypeSpec { name: SUBSCRIPTION.into(), kind });
    case.events = events;
    // Takes away the fragments and variables that only the other fields used.
    repair(case);
}

fn event(config: &GenConfig, case: &Case, field: &FieldSpec, draw: &mut Draw) -> EventSpec {
    let ids: Vec<_> = case.world.objects.iter().map(|object| object.id.clone()).collect();
    let value = world::value(config, &case.schema, &ids, &field.ty, draw);
    let fault = behaviours::fault(config, &case.schema, &case.world, &field.ty, draw);
    EventSpec { value, result: fault.unwrap_or(Behaviour::World), timing: behaviours::timing(config, draw) }
}
