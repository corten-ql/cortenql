//! What will be wanted of the query type, by all that a demand leads to.
//!
//! A selective resolver only gives the fields that it is told about, so it has to know all of them before it runs. What
//! resolvers and access checks require of their own object is in its plan, see `demand`. But they can also require
//! something of the query type, however deep they are in the response. This walks through the plans of a whole operation
//! to find that. Without a selective resolver it does not matter, and each asks for it when it runs.
use std::collections::HashMap;
use std::sync::Arc;

use crate::api::engine_object_data::GraphQLObjectType;
use crate::api::JsonMap;
use crate::runtime::execution::demand::{Demand, Part};
use crate::runtime::execution::request::RequestState;
use crate::runtime::execution::requirement::Requirement;
use crate::runtime::execution::told::MAX_TOLD_FIELDS;
use crate::runtime::value::Outcome;

/// A demand on an object of this type.
struct Wanted {
    demand: Arc<Demand>,
    object_type: GraphQLObjectType,
}

/// Finds everything that is required of the query type.
struct Search<'a> {
    request: &'a RequestState,
    found: Vec<Part>,
    todo: Vec<Wanted>,
    /// The variables that a required selection set was found with, by its address.
    known: HashMap<usize, Vec<Option<Arc<JsonMap>>>>,
}

/// The parts that a demand on an object leads to on the query type, for a selective resolver to know about them.
pub fn of_query(request: &RequestState, demand: &Arc<Demand>, object_type: &GraphQLObjectType) -> Outcome<Vec<Part>> {
    if !request.dispatcher_registry.has_selective_resolver() {
        return Ok(Vec::new());
    }
    let first = Wanted { demand: demand.clone(), object_type: object_type.clone() };
    let mut search = Search { request, found: Vec::new(), todo: vec![first], known: HashMap::new() };
    let mut fields = 0;
    while let Some(Wanted { demand, object_type }) = search.todo.pop() {
        let plan = demand.plan(request, &object_type)?;
        let is_query = request.is_query_type(&object_type.name);
        fields += plan.fields.len();
        if fields > MAX_TOLD_FIELDS {
            // Something requires itself, or the query is so large that the resolver could not be told anyway.
            break;
        }
        if let Some(check) = &plan.check {
            check.required.values().flatten().for_each(|required| search.look_at(required, None, is_query));
        }
        for field in &plan.fields {
            let arguments = field.failure.is_none().then_some(&field.key.arguments);
            let of_resolver = field.resolver.iter().flat_map(|resolver| [&resolver.object, &resolver.query]).flatten();
            let of_check = field.check.iter().flat_map(|check| check.required.values()).flatten();
            of_resolver.chain(of_check).for_each(|required| search.look_at(required, arguments, is_query));
            search.look_below(&field.below, field.definition.ty.inner_named_type())?;
        }
    }
    Ok(search.found)
}

impl Search<'_> {
    /// Remembers what is required, if that is on the query type. Otherwise it is a part of the plan already. `is_query`
    /// says that the object itself has that type: then others can ask for the same fields before this one does.
    fn look_at(&mut self, required: &Requirement, arguments: Option<&Arc<JsonMap>>, is_query: bool) {
        if required.known.is_none() {
            let of_variables = required.for_variables(self.request, arguments);
            of_variables.iter().for_each(|required| self.look_at(required, arguments, is_query));
        }
        if !required.is_on_query && !is_query {
            return;
        }
        let part = match &required.known {
            Some(Ok(known)) => known.demand.parts[0].clone(),
            Some(Err(_)) => return,
            None => required.with_unknown_variables(),
        };
        let variables = self.known.entry(required.address()).or_default();
        if variables.contains(&part.origin.variables) {
            return;
        }
        variables.push(part.origin.variables.clone());
        self.found.push(part.clone());
        let schema = self.request.active_schema.schema();
        let query = schema.schema_definition.query.as_ref().and_then(|query| schema.get_object(&query.name));
        let demand = Demand::new(vec![part]);
        self.todo.extend(query.map(|query| Wanted { demand, object_type: query.clone() }));
    }

    fn look_below(&mut self, demand: &Arc<Demand>, type_name: &str) -> Outcome<()> {
        if demand.is_empty() && demand.later.is_empty() {
            return Ok(());
        }
        let schema = &self.request.active_schema;
        for name in schema.rels().possible_object_types(type_name)?.iter() {
            let object_type = schema.schema().get_object(name).cloned();
            let demand = demand.clone();
            self.todo.extend(object_type.map(|object_type| Wanted { demand, object_type }));
        }
        Ok(())
    }
}
