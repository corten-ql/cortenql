//! What only CortenQL has: nodes, access checkers, and the selections that resolvers and checkers require.
use std::collections::{BTreeMap, BTreeSet};

use super::values::{self, Position};
use super::{used_variables, Draw, GenConfig};
use crate::case::{
    Case, CheckerSpec, Condition, ConditionKind, Denies, FieldSelection, FieldSpec, InputSpec, InputValue, NodeSpec,
    RequiredVariable, Requirement, SchemaSpec, Selection, TypeKind, TypeRef, TypeSpec, VariableSource, WorldValue,
    MUTATION, QUERY,
};
use crate::validity::overlap;

/// The interface of all nodes.
const NODE: &str = "Node";

/// Makes nodes of some object types. They implement `Node`, and get the field `id` unless they have it.
pub fn nodes(config: &GenConfig, schema: &mut SchemaSpec, draw: &mut Draw) -> Vec<NodeSpec> {
    let id = FieldSpec { name: "id".into(), arguments: Vec::new(), ty: TypeRef::named("ID").non_null() };
    let mut nodes = Vec::new();
    for ty in &mut schema.types {
        let TypeKind::Object { fields, implements } = &mut ty.kind else { continue };
        let is_node = draw.chance(config.node_weight) && ![QUERY, MUTATION, "PageInfo"].contains(&&ty.name[..]);
        match fields.iter().find(|field| field.name == "id") {
            _ if !is_node => continue,
            Some(field) if *field != id => continue,
            Some(_) => {}
            None => fields.push(id.clone()),
        }
        if !implements.iter().any(|name| name == NODE) {
            implements.push(NODE.into());
        }
        let missing = ["1", "2", "3"].into_iter().filter(|_| draw.chance(config.resolver_exception_weight));
        let missing = missing.map(str::to_owned).collect();
        let (timing, is_batching) = (super::behaviours::timing(config, draw), draw.chance(0.5));
        let is_selective = draw.chance(config.selective_weight);
        nodes.push(NodeSpec { type_name: ty.name.clone(), missing, timing, is_batching, is_selective });
    }
    if !nodes.is_empty() && schema.get(NODE).is_none() {
        let kind = TypeKind::Interface { implements: Vec::new(), fields: vec![id] };
        schema.types.push(TypeSpec { name: NODE.into(), kind });
    }
    nodes
}

/// Gives the nodes of the world their ids, and adds checkers and required selections.
pub fn generate(config: &GenConfig, case: &mut Case, draw: &mut Draw) {
    for object in &mut case.world.objects {
        if case.nodes.iter().any(|node| node.type_name == object.id.type_name) {
            object.fields.insert("id".to_owned(), WorldValue::Scalar(object.id.id.as_str().into()));
        }
    }
    let is_node_id = |coordinate: &str| case.nodes.iter().any(|node| coordinate == format!("{}.id", node.type_name));
    case.resolvers.retain(|resolver| !is_node_id(&resolver.coordinate));
    case.data.retain(|data| !is_node_id(&format!("{}.{}", data.object.type_name, data.field)));

    let mut checked: Vec<(String, Option<FieldSpec>)> = Vec::new();
    for name in case.schema.objects() {
        if name != QUERY && name != MUTATION && draw.chance(config.checker_weight) {
            checked.push((name.to_owned(), None));
        }
        for field in case.schema.fields(name) {
            if draw.chance(config.checker_weight) {
                checked.push((format!("{name}.{}", field.name), Some(field.clone())));
            }
        }
    }
    // Requirements only lead to fields that come earlier, so there are no cycles.
    let mut order: Vec<String> = case.resolvers.iter().map(|resolver| resolver.coordinate.clone()).collect();
    order.extend(checked.iter().filter(|(_, field)| field.is_some()).map(|(on, _)| on.clone()));
    for index in (1..order.len()).rev() {
        order.swap(index, draw.below(index + 1));
    }
    let mut ranks = BTreeMap::new();
    for (rank, coordinate) in order.into_iter().enumerate() {
        ranks.insert(coordinate, rank + 1);
    }

    let mut resolvers = std::mem::take(&mut case.resolvers);
    for resolver in &mut resolvers {
        resolver.is_batching = draw.chance(config.batching_weight);
        let is_mutation = resolver.coordinate.starts_with("Mutation.");
        resolver.is_selective = draw.chance(config.selective_weight) && !is_mutation;
        if draw.chance(config.requirement_weight) {
            let (type_name, field) = resolver.coordinate.split_once('.').expect("it is a field");
            let arguments = &case.schema.field(type_name, field).expect("it exists").arguments;
            let mut generator = Generator::new(config, case, &ranks, ranks[&resolver.coordinate], arguments, "r");
            let (on_object, on_query) = (draw.chance(0.8), draw.chance(0.4) || is_mutation);
            if on_object && type_name != QUERY && !is_mutation {
                generator.add_to_object(type_name, 3, draw);
            }
            if on_query {
                generator.requires.query = generator.selections(QUERY, 3, None, draw);
                if is_mutation {
                    let (alias, name) = (Some(generator.new_key()), "__typename".to_owned());
                    let (arguments, conditions, selections) = Default::default();
                    let field = FieldSelection { alias, name, arguments, conditions, selections };
                    generator.requires.query.push(Selection::Field(field));
                }
            }
            resolver.requires = generator.finish();
        }
    }
    case.resolvers = resolvers;
    for (on, field) in checked {
        let mut requires = Requirement::default();
        let type_name = on.split('.').next().expect("there is a first part");
        if draw.chance(0.6) && type_name != QUERY && type_name != MUTATION {
            let arguments = field.map(|field| field.arguments).unwrap_or_default();
            // The checker of a type only reads plain leaves, since it applies wherever the type is.
            let (limit, depth) = ranks.get(&on).map_or((0, 1), |rank| (*rank, 3));
            let mut generator = Generator::new(config, case, &ranks, limit, &arguments, "c");
            generator.add_to_object(type_name, depth, draw);
            requires = generator.finish();
        }
        let denies = *draw.pick(&[Denies::Nothing, Denies::Some, Denies::Some, Denies::Everything]);
        let (is_for_clients_only, timing) = (draw.chance(0.3), super::behaviours::timing(config, draw));
        case.checkers.push(CheckerSpec { on, denies, is_for_clients_only, timing, requires });
    }
}

struct Generator<'a> {
    config: &'a GenConfig,
    case: &'a Case,
    ranks: &'a BTreeMap<String, usize>,
    limit: usize,
    /// The arguments of the field that requires something.
    arguments: &'a [InputSpec],
    requires: Requirement,
    /// Begins the names of variables. Those of the resolver and the checker of a field must differ. See finding 013.
    prefix: &'static str,
    /// The response keys so far. Each one is used once, so everything can merge.
    keys: BTreeSet<String>,
}
impl<'a> Generator<'a> {
    fn new(
        config: &'a GenConfig,
        case: &'a Case,
        ranks: &'a BTreeMap<String, usize>,
        limit: usize,
        arguments: &'a [InputSpec],
        prefix: &'static str,
    ) -> Self {
        Self { config, case, ranks, limit, arguments, requires: Requirement::default(), prefix, keys: BTreeSet::new() }
    }
    /// What was generated. A selection that came to nothing leaves its variables.
    fn finish(self) -> Requirement {
        let Requirement { object, query, mut variables } = self.requires;
        let used = used_variables(&[&object[..], &query[..]].concat(), &[]);
        variables.retain(|variable| used.contains(&variable.name));
        Requirement { object, query, variables }
    }
    fn add_to_object(&mut self, type_name: &'a str, depth: usize, draw: &mut Draw) {
        let selections = self.selections(type_name, depth, Some(type_name), draw);
        // Those that variables need are already there.
        self.requires.object.extend(selections);
    }
    /// Whether the field can be required, for all types that the object can have.
    fn is_allowed(&self, parent: &str, field: &str) -> bool {
        let schema = &self.case.schema;
        schema.possible_types(parent).iter().all(|object| {
            let rank = self.ranks.get(&format!("{object}.{field}")).copied().unwrap_or_default();
            rank < self.limit.max(1)
        })
    }
    /// A key that nothing else in the case uses. See finding 014.
    fn new_key(&mut self) -> String {
        let key = format!("{}{}_{}", self.prefix, self.limit, self.keys.len());
        self.keys.insert(key.clone());
        key
    }
    fn key(&mut self, name: &str, draw: &mut Draw) -> Option<String> {
        if !draw.chance(0.2) && self.keys.insert(name.to_owned()) {
            return None;
        }
        let key = self.new_key();
        Some(key)
    }
    /// `object` is the type of the object that variables can come from.
    fn selections(&mut self, parent: &str, depth: usize, object: Option<&'a str>, draw: &mut Draw) -> Vec<Selection> {
        let schema = &self.case.schema;
        let mut selections = Vec::new();
        for _ in 0..draw.range((1, 3)) {
            let conditions = self.conditions(draw);
            if draw.chance(self.config.inline_fragment_weight) && depth > 1 {
                let names = schema.types.iter().map(|ty| ty.name.as_str());
                let names: Vec<_> = names.filter(|name| overlap(schema, parent, name)).collect();
                let on = (*draw.pick(&names)).to_owned();
                let selections_on = self.selections(&on, depth - 1, object, draw);
                if !selections_on.is_empty() {
                    selections.push(Selection::Inline { on: Some(on), conditions, selections: selections_on });
                }
                continue;
            }
            let can_have = |field: &&FieldSpec| {
                (depth > 1 || !schema.is_composite(field.ty.name())) && self.is_allowed(parent, &field.name)
            };
            let fields: Vec<_> = schema.fields(parent).iter().filter(can_have).collect();
            if fields.is_empty() {
                continue;
            }
            let field = *draw.pick(&fields);
            let mut below = Vec::new();
            if schema.is_composite(field.ty.name()) {
                below = self.selections(field.ty.name(), depth - 1, object, draw);
                if below.is_empty() {
                    continue;
                }
            }
            let mut arguments = Vec::new();
            for definition in &field.arguments {
                if definition.ty.is_non_null() && definition.default.is_none() || draw.chance(0.6) {
                    let config = self.config;
                    let mut variable = |position: Position<'_>, draw: &mut Draw| self.variable(position, object, draw);
                    let position = Position::of(definition);
                    let value = values::literal(config, schema, position, 1, draw, &mut variable);
                    arguments.push((definition.name.clone(), value));
                }
            }
            let (alias, name) = (self.key(&field.name, draw), field.name.clone());
            selections.push(Selection::Field(FieldSelection { alias, name, arguments, conditions, selections: below }));
        }
        selections
    }
    fn conditions(&mut self, draw: &mut Draw) -> Vec<Condition> {
        if !draw.chance(self.config.condition_weight) {
            return Vec::new();
        }
        let boolean = TypeRef::named("Boolean").non_null();
        let kind = *draw.pick(&[ConditionKind::Skip, ConditionKind::Include]);
        let variable = self.variable(Position::plain(&boolean), None, draw).map(InputValue::Variable);
        vec![Condition { kind, value: variable.unwrap_or(InputValue::Boolean(draw.chance(0.5))) }]
    }
    /// A variable with the value of an argument or of a leaf of the object, if one fits.
    fn variable(&mut self, position: Position<'_>, object: Option<&'a str>, draw: &mut Draw) -> Option<String> {
        // The variable gets the type of its place, which is nullable in a `@oneOf` input.
        if !draw.chance(0.6) || position.is_one_of {
            return None;
        }
        let fits = |ty: &TypeRef| *ty == *position.ty || *ty == position.ty.clone().non_null();
        let mut sources: Vec<(Option<&InputSpec>, &str)> = Vec::new();
        sources.extend(self.arguments.iter().filter(|a| fits(&a.ty)).map(|a| (Some(a), &a.name[..])));
        for field in object.into_iter().flat_map(|object| self.case.schema.fields(object)) {
            // The value of another scalar need not be what an argument of that type accepts.
            let is_simple = ["String", "ID", "Int", "Boolean"].contains(&field.ty.name());
            let is_plain = field.arguments.is_empty() && self.is_allowed(object.unwrap_or_default(), &field.name);
            if is_simple && is_plain && fits(&field.ty) {
                sources.push((None, &field.name));
            }
        }
        if sources.is_empty() {
            return None;
        }
        let (argument, source) = *draw.pick(&sources);
        // Upstream takes the type of the place where the variable is used.
        let (ty, source) = (position.ty.clone(), source.to_owned());
        let from = if argument.is_some() {
            VariableSource::Argument(source)
        } else {
            let key = self.new_key();
            let (arguments, conditions, selections) = Default::default();
            let field = FieldSelection { alias: Some(key.clone()), name: source, arguments, conditions, selections };
            self.requires.object.push(Selection::Field(field));
            VariableSource::Object(key)
        };
        let name = format!("{}{}", self.prefix, self.requires.variables.len());
        self.requires.variables.push(RequiredVariable { name: name.clone(), ty, from });
        Some(name)
    }
}
