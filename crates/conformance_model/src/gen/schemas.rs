//! The curated schemas: those of upstream's `ArbitraryConformanceTest.kt` and `NullBubblingConformanceTest.kt`,
//! the one of the older random test in `viaduct_engine`, and the Star Wars schema of the examples.
//!
//! They are written as SDL and read into the typed model once. Subscriptions are left out, since the engine does
//! not execute them. The Star Wars schema is without Viaduct's directives, which later milestones add, and
//! without types that repeat the shape of another one.
use std::sync::LazyLock;

use apollo_compiler::ast::{self, Definition, Document};

use crate::case::{FieldSpec, InputSpec, InputValue, SchemaSpec, TypeKind, TypeSpec};

const SDL: &[(&str, &str)] = &[
    ("trivial", "type Query { x: Int }"),
    ("simple", "type Query { x: Int, y: Int!, z: [Int] } type Mutation { x: Int, y: Int!, z: [Int] }"),
    (
        "mutation",
        "type Mutation { x: Int, y(a: Int): String, obj: Obj, objs: [Obj!] }
         type Obj { a: Int, next: Obj }
         type Query { placeholder: Int }",
    ),
    ("merge_objects", "type Query { x: Int, y: Int, q: Query }"),
    (
        "merge_unions",
        "type Foo { x: Int, u: Union }
         type Bar { y: Int, u: Union }
         union Union = Foo | Bar
         type Query { u(arg: Int): Union }",
    ),
    (
        "merge_interfaces",
        "interface I_A { a: Int }
         interface I_AA implements I_A { a: Int, aa: Int }
         interface I_B { b: Int }
         type Obj_A implements I_A { a: Int, x: Int }
         type Obj_AA_B implements I_A & I_AA & I_B { a: Int, aa: Int, b: Int, x: Int }
         type Obj_B implements I_B { b: Int, x: Int }
         type Query { a(a: Int): I_A, aa(aa: Int): I_AA, b(b: Int): I_B }",
    ),
    (
        "merge_unrelated_interfaces",
        "interface A1 { a: Int, x: Int }
         interface A2 { a: Int, y: Int }
         type Obj implements A1 & A2 { a: Int, x: Int, y: Int }
         type Query { a1(a: Int): A1, a2(a: Int): A2 }",
    ),
    (
        "input",
        "input Inp { a: Int, b: [Int], c: Int = 0, d: Int! = 0, inp: Inp }
         type Query { x(a: Int, b: [Int], c: Int = 0, d: Int! = 0, inp: Inp): Int
                      text(a: Int, b: [Int], c: Int = 0, d: Int! = 0, inp: Inp): String }",
    ),
    (
        "complex",
        "interface Node { id: ID! }
         input Inp { x: Int, y: String!, inp: Inp }
         input Inp2 @oneOf { x: Int, y: String, inp: Inp2 }
         type Foo implements Node { foo: Int, id: ID! }
         type Bar { s: String }
         union U = Foo | Bar
         type Query { x: Int, u(arg: Int!, inp: Inp!, inp2: Inp2): U, node(id: ID!): Node }",
    ),
    (
        "one_of",
        "input Inp @oneOf { a: Int, b: [Int], c: Inp, d: [Inp!] }
         type Query { q(inp: Inp): Query, s(inp: Inp): String }",
    ),
    (
        "null_bubbling",
        "type Bar { x: Int! }
         type Foo { a: [Bar], b: [Bar!], c: [Bar]!, d: [Bar!]!, foo: Foo! }
         type Query { foo: Foo, foos: [[Foo!]!] }
         type Mutation { foo: Foo!, bars: [Bar!], x: Int }",
    ),
    // The one of `arbitrary_conformance_test.rs`.
    (
        "mixed",
        "type Query { s(n: Int = 7): String a: A b: B! c: C i: I u: [U] j: [J!] l: [[I!]!] }
         interface I { s(n: Int = 7): String i: I u: U r: String! }
         interface J { j: J t: String }
         type A implements I { s(n: Int = 7): String i: I u: U r: String! a: A! b: [B!] l: [[J]] }
         type B implements I & J { s(n: Int = 7): String i: I u: U r: String! j: J t: String c: C! m: [String!]! }
         type C implements J { j: J t: String u: [U]! }
         union U = A | B | C",
    ),
    (
        "star_wars",
        "interface Node { id: ID! }
         enum Climate { ARID TEMPERATE TROPICAL }
         type PageInfo { hasNextPage: Boolean! hasPreviousPage: Boolean! startCursor: String endCursor: String }
         type Character implements Node {
           id: ID! name: String birthYear: String height: Int mass: Float isAdult: Boolean homeworld: Planet
           species: Species filmCount: Int characterProfile(includeDetails: Boolean! = false): String
           characterStats(minAge: Int, maxAge: Int): String formattedDescription(format: String = \"default\"): String
         }
         type CharactersConnection { edges: [CharacterEdge] pageInfo: PageInfo! }
         type CharacterEdge { node: Character cursor: String! }
         type Film implements Node {
           id: ID! title: String episodeID: Int producers: [String] characters(limit: Int): [Character]
           planets(limit: Int): [Planet] mainCharacters: [Character]
         }
         type Planet implements Node {
           id: ID! name: String gravity: Float climates: [Climate] residents(limit: Int): [Character!]
           films(limit: Int): [Film!]
         }
         type Species implements Node { id: ID! name: String averageLifespan: Int homeworld: Planet }
         input CharacterSearchInput @oneOf { byName: String byId: ID byBirthYear: String }
         input CreateCharacterInput { name: String! height: Int mass: Float homeworldId: ID climates: [Climate!] }
         input AddCharacterToFilmInput { filmId: ID! characterId: ID }
         type AddCharacterToFilmPayload { character: Character film: Film }
         type Query {
           node(id: ID!): Node nodes(ids: [ID!]!): [Node]!
           searchCharacter(search: CharacterSearchInput!): Character
           characterSummaryByName(name: String!): String
           planetSummary(climate: Climate! = ARID, climates: [Climate!]): String!
           allCharacters(limit: Int): [Character]
           allCharactersConnection(first: Int, after: String): CharactersConnection
           allFilms(limit: Int): [Film]
         }
         type Mutation {
           createCharacter(input: CreateCharacterInput!): Character
           updateCharacterName(id: ID!, name: String!): Character
           deleteCharacter(id: ID!): Boolean
           renameCharacterSummary(id: ID!, name: String!): String
           addCharacterToFilm(input: AddCharacterToFilmInput!): AddCharacterToFilmPayload
         }",
    ),
];

static CURATED: LazyLock<Vec<(&str, SchemaSpec)>> =
    LazyLock::new(|| SDL.iter().map(|(name, sdl)| (*name, parse(sdl))).collect());

/// All curated schemas by name.
pub fn curated() -> &'static [(&'static str, SchemaSpec)] {
    &CURATED
}
/// The curated schema with this name.
pub fn get(name: &str) -> SchemaSpec {
    let found = curated().iter().find(|(known, _)| *known == name);
    found.unwrap_or_else(|| panic!("there is no curated schema {name}")).1.clone()
}

/// Reads the parts of SDL that the model has. The text is one of those above, so a mistake in it is a panic.
pub(crate) fn parse(sdl: &str) -> SchemaSpec {
    let document = Document::parse(sdl, "curated.graphqls").expect("a curated schema parses");
    let names = |names: &[apollo_compiler::Name]| names.iter().map(ToString::to_string).collect::<Vec<_>>();
    let types = document.definitions.iter().map(|definition| {
        let (name, kind) = match definition {
            Definition::ObjectTypeDefinition(ty) => {
                let fields = ty.fields.iter().map(|field| parse_field(field)).collect();
                (&ty.name, TypeKind::Object { implements: names(&ty.implements_interfaces), fields })
            }
            Definition::InterfaceTypeDefinition(ty) => {
                let fields = ty.fields.iter().map(|field| parse_field(field)).collect();
                (&ty.name, TypeKind::Interface { implements: names(&ty.implements_interfaces), fields })
            }
            Definition::UnionTypeDefinition(ty) => (&ty.name, TypeKind::Union { members: names(&ty.members) }),
            Definition::EnumTypeDefinition(ty) => {
                let values = ty.values.iter().map(|value| value.value.to_string()).collect();
                (&ty.name, TypeKind::Enum { values })
            }
            Definition::InputObjectTypeDefinition(ty) => {
                let fields = ty.fields.iter().map(|field| parse_input(field)).collect();
                (&ty.name, TypeKind::Input { one_of: ty.directives.has("oneOf"), fields })
            }
            other => panic!("the model has no {other:?}"),
        };
        TypeSpec { name: name.to_string(), kind }
    });
    SchemaSpec { types: types.collect() }
}
fn parse_field(field: &ast::FieldDefinition) -> FieldSpec {
    let arguments = field.arguments.iter().map(|argument| parse_input(argument)).collect();
    FieldSpec { name: field.name.to_string(), arguments, ty: field.ty.to_string().parse().expect("a type") }
}
fn parse_input(input: &ast::InputValueDefinition) -> InputSpec {
    let default = input.default_value.as_ref().map(|value| parse_value(value));
    InputSpec { name: input.name.to_string(), ty: input.ty.to_string().parse().expect("a type"), default }
}
fn parse_value(value: &ast::Value) -> InputValue {
    match value {
        ast::Value::Null => InputValue::Null,
        ast::Value::Int(value) => InputValue::Int(value.try_to_i32().expect("32 bits")),
        ast::Value::Boolean(value) => InputValue::Boolean(*value),
        ast::Value::String(value) => InputValue::String(value.clone()),
        ast::Value::Enum(value) => InputValue::Enum(value.to_string()),
        other => panic!("no curated schema has the default {other:?}"),
    }
}
