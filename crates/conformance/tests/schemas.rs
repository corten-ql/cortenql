//! Section 6.8 of `docs/test-system-design.md`: schemas as text, and the parts of them that `@scope` shows.
use std::collections::{BTreeMap, BTreeSet};
use std::panic::{catch_unwind, AssertUnwindSafe};

use apollo_compiler::ast::{FieldDefinition, InputValueDefinition};
use apollo_compiler::schema::ExtendedType;
use apollo_compiler::{Node, Schema};
use viaduct_conformance::adapter;
use viaduct_conformance::corpus::Known;
use viaduct_conformance::property::check_by;
use viaduct_conformance_model::case::{Case, SchemaSpec};
use viaduct_conformance_model::gen::exclusion::LOST_CIRCLE;
use viaduct_conformance_model::gen::{Draw, GenConfig};
use viaduct_conformance_model::scope::{self, Scopes, Scoping, SCOPES};
use viaduct_conformance_model::validity;
use viaduct_engine::api::document_parser;
use viaduct_graphql::ast_node;
use viaduct_graphql::graphql_schema::GraphQLSchema;
use viaduct_graphql::scoped_schema_builder::{SchemaScopingMode, SchemaView, ScopedSchemaBuilder};
use viaduct_graphql::type_definition_registry::TypeDefinitionRegistry;

/// The members of each type, and everything that matters about them.
type Shape = BTreeMap<String, BTreeSet<String>>;

/// The shape of those types that the case has. The engine adds others.
fn shape(schema: &Schema, of: &SchemaSpec) -> Shape {
    let input = |input: &InputValueDefinition| {
        format!("{}: {} = {:?}", input.name, input.ty, input.default_value.as_ref().map(ToString::to_string))
    };
    let field = |field: &Node<FieldDefinition>| {
        let arguments: Vec<_> = field.arguments.iter().map(|argument| input(argument)).collect();
        format!("{}({}): {}", field.name, arguments.join(", "), field.ty)
    };
    let interface = |name: &apollo_compiler::Name| format!("implements {name}");
    let members = |ty: &ExtendedType| -> BTreeSet<String> {
        match ty {
            ExtendedType::Scalar(_) => BTreeSet::new(),
            ExtendedType::Object(ty) => {
                let interfaces = ty.implements_interfaces.iter().map(|name| interface(name));
                ty.fields.values().map(|f| field(&f.node)).chain(interfaces).collect()
            }
            ExtendedType::Interface(ty) => {
                let interfaces = ty.implements_interfaces.iter().map(|name| interface(name));
                ty.fields.values().map(|f| field(&f.node)).chain(interfaces).collect()
            }
            ExtendedType::Union(ty) => ty.members.iter().map(|name| name.to_string()).collect(),
            ExtendedType::Enum(ty) => ty.values.keys().map(ToString::to_string).collect(),
            ExtendedType::InputObject(ty) => {
                let one_of = ty.directives.has("oneOf").then(|| "oneOf".to_owned());
                ty.fields.values().map(|field| input(field)).chain(one_of).collect()
            }
        }
    };
    let types = of.types.iter().filter_map(|ty| Some((ty.name.clone(), members(schema.types.get(ty.name.as_str())?))));
    types.collect()
}
fn expected_shape(spec: &SchemaSpec) -> Result<Shape, String> {
    let sdl = validity::sdl_for_apollo(spec);
    let schema = Schema::parse_and_validate(sdl, "schema").map_err(|error| validity::messages(&error.errors))?;
    Ok(shape(&schema, spec))
}
fn same(what: &str, expected: &Shape, actual: &Shape) -> Result<(), String> {
    if expected == actual {
        return Ok(());
    }
    Err(format!("{what} gives\n{actual:#?}\ninstead of\n{expected:#?}"))
}

/// Printing a schema and reading it again changes nothing.
fn check_text(schema: &GraphQLSchema, of: &SchemaSpec) -> Result<(), String> {
    let sdl = schema.registry().to_sdl();
    let registry = TypeDefinitionRegistry::parse(&sdl, "again").map_err(|error| format!("{error}\n{sdl}"))?;
    if registry.to_sdl() != sdl {
        return Err(format!("printed again, this is different:\n{sdl}\n{}", registry.to_sdl()));
    }
    let again = GraphQLSchema::make_unexecutable_schema(registry).map_err(|error| format!("{error}\n{sdl}"))?;
    same("reading again what was printed", &shape(schema, of), &shape(&again, of))
}

#[test]
fn text() {
    let judge = |case: &Case, _| {
        let schema = adapter::schema(case).map_err(|error| error.to_string())?;
        same("the engine", &expected_shape(&case.schema)?, &shape(schema.schema(), &case.schema))?;
        check_text(schema.schema(), &case.schema)?;
        Ok(["schema"])
    };
    check_by("text", GenConfig::default(), &[("schema", 100)], judge, |_| String::new());
}

/// Whether a field has an argument of a type that the view does not have. Upstream does not look at arguments, so
/// there is no rule for such a field.
fn has_lost_argument(schema: &SchemaSpec, view: &SchemaSpec) -> bool {
    let fields = schema.types.iter().flat_map(|ty| schema.fields(&ty.name));
    let mut names = fields.flat_map(|field| &field.arguments).map(|argument| argument.ty.name());
    names.any(|name| schema.get(name).is_some() && view.get(name).is_none())
}
fn judge_scopes(case: &Case, number: u64, is_excluded: bool) -> Result<&'static str, String> {
    let mut draw = Draw::new(number);
    let scoping = Scoping::generate(&case.schema, &mut draw);
    let selected = scope::some(&Scopes::from(SCOPES), 0.3, &mut draw);
    let sdl = scoping.to_sdl(&case.schema);
    let with_schema = |problem: String| format!("{problem}\nfor {selected:?} of\n{sdl}");
    let schema = match adapter::schema_of(&case.schema, sdl.clone()) {
        // The engine demands a `PageInfo` like that of the Relay specification, without extensions.
        Err(error) if error.to_string().contains("PageInfo type does not conform") => return Ok("other_page_info"),
        schema => schema.map_err(|error| with_schema(error.to_string()))?,
    };
    let complete = shape(schema.schema(), &case.schema);
    same("the schema with scopes", &expected_shape(&case.schema)?, &complete).map_err(with_schema)?;

    let mode = SchemaScopingMode::scope_aware(SCOPES).map_err(|error| error.to_string())?;
    let view = SchemaView::scoped(selected.iter().copied()).map_err(|error| error.to_string())?;
    let actual = ScopedSchemaBuilder::new(schema.schema().clone(), mode).build(&view);
    if !scoping.follows_rules(&case.schema) {
        return match actual {
            Ok(_) => Err(with_schema("a reference that nobody can see is accepted".into())),
            Err(_) => Ok("broken_rule"),
        };
    }
    let expected = scoping.view(&case.schema, &selected);
    if has_lost_argument(&case.schema, &expected) {
        return Ok("lost_argument");
    }
    let actual = match (actual, expected_shape(&expected)) {
        (Ok(actual), _) => actual,
        // Nothing is left that could be a schema.
        (Err(_), Err(_)) => return Ok("no_view"),
        (Err(_), Ok(_)) if is_excluded && scoping.loses_circle(&case.schema, &selected) => return Ok("lost_circle"),
        (Err(error), Ok(_)) => return Err(with_schema(format!("there is a view, but: {error}"))),
    };
    let view = shape(&actual.filtered, &case.schema);
    for (name, members) in &view {
        let all = &complete[name];
        if !members.is_subset(all) {
            return Err(with_schema(format!("{name} has {members:?} and not only {all:?}")));
        }
    }
    // Without a `Query` of its own the view only has types that lead to each other.
    let expected = expected_shape(&expected).unwrap_or_default();
    for (name, members) in &expected {
        let actual = view.get(name).cloned().unwrap_or_default();
        // What leads to types that only lead to each other can be there too.
        if let Some(missing) = members.difference(&actual).next() {
            return Err(with_schema(format!("{name} does not have {missing}")));
        }
        let hidden = actual.difference(members).find(|member| !leads_nowhere(member, &view, &expected));
        if let Some(hidden) = hidden {
            return Err(with_schema(format!("{name} shows {hidden}")));
        }
    }
    check_text(&actual.filtered, &case.schema).map_err(with_schema)?;
    Ok(if view == complete { "everything" } else { "a_part" })
}
/// Whether the member refers to a type that the engine kept although nothing but such types can be reached from it.
fn leads_nowhere(member: &str, view: &Shape, expected: &Shape) -> bool {
    // The forms that `shape` writes: `name(arguments): Type`, `name: Type = default`, `implements Name` and `Name`.
    let ty = match (member.rsplit_once("): "), member.split_once(" = ")) {
        (Some((_, ty)), _) => ty,
        (None, Some((input, _))) => input.rsplit(' ').next().unwrap_or(input),
        (None, None) => member.trim_start_matches("implements "),
    };
    let ty = ty.replace(['[', ']', '!'], "");
    view.contains_key(&ty) && !expected.contains_key(&ty)
}

#[test]
fn scopes() {
    let required = [("a_part", 15), ("broken_rule", 3), ("no_view", 1)];
    let is_excluded = Known::load().excluded().contains(LOST_CIRCLE);
    let judge = |case: &Case, number| judge_scopes(case, number, is_excluded).map(|feature| [feature]);
    check_by("scopes", GenConfig::default(), &required, judge, |_| String::new());
}

/// `U` only leads to `A`, which leads to nothing that is visible. With other names `U` is removed as well.
#[test]
fn scopes_in_a_circle() {
    let mut different = Vec::new();
    for names in [["A", "B", "U"], ["U", "B", "A"]] {
        let [a, b, u] = names;
        let sdl = format!(
            "type {a} @scope(to: [\"*\"]) {{ b: {b} }} type {b} @scope(to: [\"partner\"]) {{ u: {u} }} \
             union {u} @scope(to: [\"*\"]) = {a} type Query @scope(to: [\"*\"]) {{ q: Int }}"
        );
        let spec = SchemaSpec { types: Vec::new() };
        let schema = adapter::schema_of(&spec, sdl).expect("it is valid");
        let mode = SchemaScopingMode::scope_aware(SCOPES).expect("these are scopes");
        let view = SchemaView::scoped(["internal"]).expect("it is a scope");
        if let Err(error) = ScopedSchemaBuilder::new(schema.schema().clone(), mode).build(&view) {
            different.push((names.concat(), error.to_string()));
        }
    }
    Known::load().compare("circle: ", &different);
}

/// Wrong text gives an error, whatever characters it has.
#[test]
fn mistakes_in_unusual_text() {
    let texts = ["é", "😀", "a\u{301}", "\u{10ffff}", "漢字漢字", "\\u{1F600}"];
    let documents =
        ["{ a(b: \"TEXT\" }", "{ a } TEXT", "{ a(b: \"TEXT\") \"TEXT\" }", "{ a # TEXT\n", "\"TEXT", "\"\"\"TEXT"];
    let schemas = [
        "\"TEXT\" type Query { a: Nope }",
        "type Query { \"TEXT\" a: Nope }",
        "type Query { a(x: Int = \"TEXT\", y: Nope): Int }",
        "type Query { a: Int @deprecated(reason: \"TEXT\", nope: \"TEXT\") }",
        "type Query { a: Int } TEXT",
        "\"\"\"\nTEXT\n\"\"\" type Query { a(x: Int = \"TEXT\"): Nope }",
    ];
    type Parse = fn(&str) -> bool;
    let parse_document: Parse = |text| document_parser::parse_document(text).is_ok();
    let parse_node: Parse = |text| ast_node::parse_document(text).is_ok();
    let parse_schema: Parse = |text| GraphQLSchema::parse(text, "schema").is_ok();
    let functions: [(&str, Parse, &[&str]); 3] = [
        ("document_parser::parse_document", parse_document, &documents),
        ("ast_node::parse_document", parse_node, &documents),
        ("GraphQLSchema::parse", parse_schema, &schemas),
    ];
    let (mut panics, mut accepted) = (Vec::new(), Vec::new());
    for (name, parse, templates) in functions {
        for template in templates {
            for text in texts {
                let input = template.replace("TEXT", text);
                match catch_unwind(AssertUnwindSafe(|| parse(&input))) {
                    Ok(is_accepted) => accepted.extend(is_accepted.then(|| format!("{name} {input}"))),
                    Err(_) => panics.push((format!("{name} {input:?}"), "it panics".to_owned())),
                }
            }
        }
    }
    // An error about two files shows parts of both. Where these are matters, so there are some places for each text.
    for (text, space) in texts.iter().flat_map(|text| (0..4).map(move |space| (text, " ".repeat(space)))) {
        let second = format!("enum E {{ {space}\"{}\" A }} interface Face {{ b: Int }}", text.repeat(20));
        let parse = || {
            let mut registry = TypeDefinitionRegistry::new();
            for (name, sdl) in [("a", "type Query implements Face { a: Int }"), ("b", &second)] {
                registry.parse_more(sdl, name).expect("the definitions are fine");
            }
            GraphQLSchema::make_unexecutable_schema(registry).is_ok()
        };
        match catch_unwind(AssertUnwindSafe(parse)) {
            Ok(is_accepted) => accepted.extend(is_accepted.then(|| second.clone())),
            Err(_) => panics.push((format!("two files {text}"), "it panics".to_owned())),
        }
    }
    assert!(accepted.is_empty(), "{accepted:#?}");
    Known::load().compare("text: ", &panics);
}

/// Schemas and whether graphql-java accepts them, which was run with `UnExecutableSchemaGenerator` of version 26.2.
#[test]
fn default_values() {
    let schemas = [
        (true, "type Query { a(x: Int = 1): Int }"),
        (true, "input I { a: Int } type Query { a(x: I = {a: 1}): Int }"),
        (false, "type Query { a(x: Int = \"a\"): Int }"),
        (false, "input I { a: Int = \"a\" } type Query { a(x: I): Int }"),
        (false, "enum E { A } type Query { a(x: E = B): Int }"),
        (false, "type Query { a(x: Int! = null): Int }"),
        (false, "input I { a: Int } type Query { a(x: I = {b: 1}): Int }"),
        (false, "input I @oneOf { a: Int b: Int } type Query { a(x: I = {a: 1, b: 1}): Int }"),
    ];
    let mut different = Vec::new();
    for (expected, sdl) in schemas {
        let actual = GraphQLSchema::parse(sdl, "schema").is_ok();
        if actual != expected {
            different.push((sdl.to_owned(), format!("accepted: {actual}, but by graphql-java: {expected}")));
        }
    }
    Known::load().compare("default: ", &different);
}
