//! Random requests to the parity app. The generator of the conformance tests makes documents that are valid, and this
//! puts values into them that lead somewhere, such as the IDs of nodes that exist.
use std::hash::{DefaultHasher, Hash, Hasher};

use apollo_compiler::ast::{Definition, Directive, Document, OperationType, Selection as Selected};
use apollo_compiler::{Name, Node, Schema};
use base64::prelude::{Engine as _, BASE64_STANDARD, BASE64_URL_SAFE_NO_PAD};
use cortenql_conformance_model::case::{InputValue, SchemaSpec, Selection};
use cortenql_conformance_model::gen::{operation, schemas, Draw, GenConfig, EXCLUDABLE};
use serde_json::{json, Value};

/// What Viaduct and CortenQL add to every schema, as far as clients see it.
const DEFAULTS: &str = "
    interface Node { id: ID! }
    type PageInfo { hasNextPage: Boolean! hasPreviousPage: Boolean! startCursor: String endCursor: String }
    type Query { node(id: ID!): Node nodes(ids: [ID!]!): [Node]! }
    type Mutation";
const SCHEMA: [&str; 5] = [
    include_str!("../schema/values.graphqls"),
    include_str!("../schema/authors.graphqls"),
    include_str!("../schema/books.graphqls"),
    include_str!("../schema/magazines.graphqls"),
    include_str!("../schema/operations.graphqls"),
];
/// The fields that only resolvers see.
const HIDDEN: [&str; 4] = ["secret", "stats", "owner", "holder"];

/// Requests of this seed, in the form that both apps read.
pub fn random(seed: u64, count: u64) -> Vec<Value> {
    let schema = schema();
    (0..count).map(|index| request(&schema, seed.wrapping_mul(1_000_003).wrapping_add(index))).collect()
}

fn schema() -> SchemaSpec {
    let sdl = format!("{DEFAULTS}\n{}", SCHEMA.join("\n"));
    // Extensions are folded in. The directives of CortenQL have no definition here, which does not matter.
    let schema = Schema::builder().adopt_orphan_extensions().parse(sdl, "schema.graphqls").build();
    let schema = schema.unwrap_or_else(|problem| panic!("{problem}"));
    let mut document = Document::parse(schema.to_string(), "schema.graphqls").expect("a printed schema can be parsed");
    document.definitions.retain_mut(|definition| match definition {
        Definition::ObjectTypeDefinition(ty) => {
            ty.make_mut().fields.retain(|field| !HIDDEN.contains(&field.name.as_str()));
            true
        }
        Definition::InterfaceTypeDefinition(_)
        | Definition::UnionTypeDefinition(_)
        | Definition::EnumTypeDefinition(_)
        | Definition::InputObjectTypeDefinition(_) => true,
        _ => false,
    });
    schemas::parse(&document.to_string())
}

fn request(schema: &SchemaSpec, seed: u64) -> Value {
    let excluded = EXCLUDABLE.iter().map(|feature| (*feature).to_owned()).collect();
    let config = GenConfig { mutation_weight: 0.15, max_selection_set_depth: 5, excluded, ..GenConfig::default() };
    let mut draw = Draw::new(seed);
    loop {
        let (mut spec, variables) = operation::generate(&config, schema, &mut draw);
        let mut values = Values { salt: seed, variables: json!(variables) };
        spec.operations.iter_mut().for_each(|operation| values.fill(&mut operation.selections));
        spec.fragments.iter_mut().for_each(|fragment| values.fill(&mut fragment.selections));
        let mut query = spec.to_document();
        let count = |name: &str| query.matches(name).count();
        // Viaduct has loaded a renamed author before the next mutation, even if only its ID is selected. We load it when
        // something reads it. So two of these can show different names.
        if count("rename(") + count("pipeline(") > 1 {
            continue;
        }
        let is_mutation = query.contains("mutation");
        let is_deferred = !is_mutation && draw.chance(0.3);
        if is_deferred {
            query = with_defer(&query, &mut draw);
        }
        return json!({
            "name": format!("random-{seed}"),
            "query": query,
            "variables": values.variables,
            "operationName": spec.operation_name,
            "viewer": draw.pick(&[None, Some("a1"), Some("a2"), Some("admin"), Some("admin"), Some("blocked")]),
            "schema": if draw.chance(0.03) { "PUBLIC" } else { "BASE" },
            "defer": is_deferred,
            // In Viaduct, a mutation can fail with "Parent job is Completed" if selective resolvers run again.
            "runs_again": !is_mutation && draw.chance(0.5),
        });
    }
}

struct Values {
    salt: u64,
    variables: Value,
}
impl Values {
    fn fill(&mut self, selections: &mut [Selection]) {
        for selection in selections {
            match selection {
                Selection::Field(field) => {
                    for (name, value) in &mut field.arguments {
                        self.fill_literal(&field.name, name, value);
                    }
                    self.fill(&mut field.selections);
                }
                Selection::Inline { selections, .. } => self.fill(selections),
                Selection::Spread { .. } => {}
            }
        }
    }
    fn fill_literal(&mut self, field: &str, name: &str, value: &mut InputValue) {
        match value {
            InputValue::List(items) => items.iter_mut().for_each(|item| self.fill_literal(field, name, item)),
            InputValue::Object(fields) => {
                fields.iter_mut().for_each(|(name, value)| self.fill_literal(field, name, value));
            }
            InputValue::Variable(variable) => {
                let mut value = self.variables[variable.as_str()].take();
                self.fill_json(field, name, &mut value);
                // Reading a missing one gives null, which must not become a value.
                if let Some(place) = self.variables.get_mut(variable.as_str()) {
                    *place = value;
                }
            }
            InputValue::Int(number) => match self.useful(field, name, &json!(number)) {
                Some(Value::String(text)) => *value = InputValue::String(text),
                Some(useful) => *number = useful.as_i64().expect("it is small") as i32,
                None => {}
            },
            InputValue::String(text) => {
                if let Some(Value::String(useful)) = self.useful(field, name, &json!(text)) {
                    *text = useful;
                }
            }
            _ => {}
        }
    }
    fn fill_json(&self, field: &str, name: &str, value: &mut Value) {
        match value {
            Value::Array(items) => items.iter_mut().for_each(|item| self.fill_json(field, name, item)),
            Value::Object(fields) => fields.iter_mut().for_each(|(name, value)| self.fill_json(field, name, value)),
            Value::Null => {}
            leaf => {
                if let Some(useful) = self.useful(field, name, leaf) {
                    *leaf = useful;
                }
            }
        }
    }
    /// A value that means something for the argument or input field, or `None` if any value does. The same value is
    /// always replaced by the same one, since fields that are merged must have the same arguments.
    fn useful(&self, field: &str, name: &str, value: &Value) -> Option<Value> {
        let mut hasher = DefaultHasher::new();
        (self.salt, name, value.to_string()).hash(&mut hasher);
        let mut draw = Draw::new(hasher.finish());
        if field == "scalars" {
            return None;
        }
        let id = match (field, name) {
            ("book", "id") | (_, "book") => Some("Book"),
            ("node" | "nodes" | "viaNode", _) => Some(*draw.pick(&["Author", "Book", "Magazine", "Pamphlet"])),
            (_, "id" | "authorId" | "author") | ("authors", "ids") => Some("Author"),
            (_, "ids") => Some(*draw.pick(&["Book", "Magazine", "Pamphlet"])),
            _ => None,
        };
        if let Some(type_name) = id {
            return Some(self::id(type_name, &mut draw).into());
        }
        Some(match name {
            "after" | "before" => cursor(*draw.pick(&[0, 1, 2, 3, 6, 11, 50])).into(),
            "text" => (*draw.pick(&["", "a", "abm", "xpt", "At3", "mzb"])).into(),
            "color" => (*draw.pick(&["blue", "bad", "Ü"])).into(),
            "kind" if value.is_string() => (*draw.pick(&["up", "null", "omit", "extra", "bad"])).into(),
            "limit" | "length" | "first" | "last" => (*draw.pick(&[-1, 0, 1, 2, 3, 5, 20])).into(),
            "n" | "plus" | "size" => (*draw.pick(&[0, 1, 2, 3, 4, 5, 9])).into(),
            "by" | "level" | "min" | "from" | "to" | "ns" | "kind" | "kinds" | "ratings" | "depth" => {
                (*draw.pick(&[0, 1, 2, 3, 4, 5])).into()
            }
            _ => return None,
        })
    }
}

/// Mostly the ID of a node that exists.
fn id(type_name: &str, draw: &mut Draw) -> String {
    if draw.chance(0.05) {
        return (*draw.pick(&["junk", "", "VGlwOjE="])).to_owned();
    }
    let (letter, count) = match type_name {
        "Author" => ("a", 7),
        "Book" => ("b", 13),
        "Magazine" => ("m", 5),
        // A batch with p6 fails, and it depends on time what else is in a batch.
        _ => ("p", 5),
    };
    let most = if draw.chance(0.3) { count } else { 4 };
    BASE64_STANDARD.encode(format!("{type_name}:{letter}{}", draw.range((1, most))))
}
/// As Viaduct writes it. The app reads it as one of CortenQL.
fn cursor(offset: i32) -> String {
    BASE64_URL_SAFE_NO_PAD.encode(format!("__viaduct:idx:{offset}"))
}

/// The document with `@defer` at some fragments.
fn with_defer(query: &str, draw: &mut Draw) -> String {
    fn defer(selections: &mut [Selected], count: &mut usize, draw: &mut Draw) {
        for selection in selections {
            let directives = match selection {
                Selected::Field(field) => {
                    defer(&mut field.make_mut().selection_set, count, draw);
                    continue;
                }
                Selected::FragmentSpread(spread) => &mut spread.make_mut().directives,
                Selected::InlineFragment(fragment) => {
                    let fragment = fragment.make_mut();
                    defer(&mut fragment.selection_set, count, draw);
                    &mut fragment.directives
                }
            };
            if draw.chance(0.6) {
                *count += 1;
                let label = apollo_compiler::ast::Argument {
                    name: Name::new_static_unchecked("label"),
                    value: Node::new(format!("d{count}").as_str().into()),
                };
                let arguments = vec![Node::new(label)];
                directives.push(Node::new(Directive { name: Name::new_static_unchecked("defer"), arguments }));
            }
        }
    }
    let mut document = Document::parse(query, "request").expect("the generator makes valid documents");
    let mut count = 0;
    for definition in &mut document.definitions {
        match definition {
            Definition::OperationDefinition(it) if it.operation_type == OperationType::Query => {
                defer(&mut it.make_mut().selection_set, &mut count, draw);
            }
            Definition::FragmentDefinition(it) => defer(&mut it.make_mut().selection_set, &mut count, draw),
            _ => {}
        }
    }
    document.to_string()
}
