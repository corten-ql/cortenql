use super::{get, names, schema};
use crate::schema::cortenql_reverse_schema::CortenQLReverseSchema;
use crate::schema::cortenql_schema::{CortenQLSchema, Def, Definition};

/// What refers to a type or, with `@`, to a directive. Coordinates of fields and arguments include
/// what they are in.
fn inbound(schema: &CortenQLSchema, target: &str) -> Vec<String> {
    let reverse = CortenQLReverseSchema::new(schema);
    let show = |def: &Def<'_>| match def {
        Def::Field(field) => field.coordinate(),
        Def::EnumValue(value) => format!("{}.{}", value.containing_def().name(), value.name()),
        Def::Arg(_) => format!("{}({}:)", def.top_level().name(), def.name()),
        Def::Type(_) | Def::Directive(_) => def.name().to_owned(),
    };
    let mut all: Vec<_> = reverse.inbound_defs(find(schema, target)).unwrap().iter().map(show).collect();
    all.sort();
    all
}
fn top_level(schema: &CortenQLSchema, target: &str) -> Vec<String> {
    let reverse = CortenQLReverseSchema::new(schema);
    let mut all = names(reverse.referencing_top_level_defs(find(schema, target)).unwrap());
    all.sort_unstable();
    all.into_iter().map(Into::into).collect()
}
fn find<'s>(schema: &'s CortenQLSchema, target: &str) -> Def<'s> {
    match target.strip_prefix('@') {
        Some(directive) => schema.get_directive(directive).unwrap().into(),
        None => get(schema, target).into(),
    }
}

#[test]
fn fields_and_arguments_refer_to_their_base_type() {
    let schema = schema(
        "scalar Custom  enum E { A }  interface I { id: ID! }  input In { x: Int }  input Config { x: Int }
         type Obj implements I { id: ID! }  union U = Obj
         directive @d(config: Config, status: E) on FIELD_DEFINITION
         type Query { s: Custom e: E! i: [I] o: [Obj!]! u: U f(input: In): String }",
    );
    for (target, expected, expected_top_level) in [
        ("Custom", vec!["Query.s"], vec!["Query"]),
        ("E", vec!["Query.e", "d(status:)"], vec!["Query", "d"]),
        ("I", vec!["Obj", "Query.i"], vec!["Obj", "Query"]),
        ("Obj", vec!["Query.o", "U"], vec!["Query", "U"]),
        ("U", vec!["Query.u"], vec!["Query"]),
        ("In", vec!["Query(input:)"], vec!["Query"]),
        ("Config", vec!["d(config:)"], vec!["d"]),
        ("Query", vec![], vec![]),
        ("@d", vec![], vec![]),
    ] {
        assert_eq!(inbound(&schema, target), expected, "{target}");
        assert_eq!(top_level(&schema, target), expected_top_level, "{target}");
    }
}

#[test]
fn the_methods_for_one_kind_split_the_inbound_definitions() {
    let schema = schema(
        "interface I { id: ID! }  type Obj implements I { id: ID! ref: I }  enum E { A }
         directive @d(e: E) on OBJECT
         type Query implements I { id: ID! i: I f(e: E): E }",
    );
    let reverse = CortenQLReverseSchema::new(&schema);
    let i = get(&schema, "I");
    assert_eq!(names(reverse.inbound_fields(i).unwrap()), ["ref", "i"]);
    assert_eq!(names(reverse.inbound_type_defs(i).unwrap()), ["Obj", "Query"]);
    assert!(reverse.inbound_field_args(i).unwrap().is_empty());
    let e = get(&schema, "E");
    assert_eq!(names(reverse.inbound_fields(e).unwrap()), ["f"]);
    assert_eq!(names(reverse.inbound_field_args(e).unwrap()), ["e"]);
    assert_eq!(names(reverse.inbound_directive_args(e).unwrap()), ["e"]);
    assert!(reverse.inbound_type_defs(e).unwrap().is_empty());
    let field = get(&schema, "Query").field("f").unwrap();
    assert!(reverse.inbound_defs(field).unwrap().is_empty());
}

#[test]
fn types_refer_to_their_interfaces_and_members_as_written() {
    let schema = schema(
        "interface Base { id: ID! }  interface Sub implements Base { id: ID! }  interface Named { name: String }
         type A implements Sub & Base { id: ID! }  extend type A implements Named { name: String }
         type B { x: Int }  union U1 = A  extend union U1 = B  union U2 = A
         type Query { a: Int }",
    );
    assert_eq!(inbound(&schema, "Base"), ["A", "Sub"]);
    assert_eq!(inbound(&schema, "Sub"), ["A"]);
    assert_eq!(inbound(&schema, "Named"), ["A"]);
    assert_eq!(inbound(&schema, "A"), ["U1", "U2"]);
    assert_eq!(inbound(&schema, "B"), ["U1"]);
}

#[test]
fn applied_directives_refer_to_their_definition() {
    let schema = schema(
        "directive @d on OBJECT | INTERFACE | ENUM | INPUT_OBJECT | SCALAR | UNION
         directive @part on FIELD_DEFINITION | ARGUMENT_DEFINITION | ENUM_VALUE
         directive @tag(name: String! @part) repeatable on FIELD_DEFINITION
         scalar S @d  enum E @d { V1 @part V2 }  input I @d { x: Int }  interface Iface @d { x: String }
         type Obj implements Iface @d { x: String }  union U @d = Obj
         type Query { f(a: Int @part): String @part  g: Int @tag(name: \"a\") @tag(name: \"b\") }",
    );
    assert_eq!(inbound(&schema, "@d"), ["E", "I", "Iface", "Obj", "S", "U"]);
    assert_eq!(inbound(&schema, "@part"), ["E.V1", "Query(a:)", "Query.f", "tag(name:)"]);
    assert_eq!(top_level(&schema, "@part"), ["E", "Query", "tag"]);
    assert_eq!(inbound(&schema, "@tag"), ["Query.g"]);
}

#[test]
fn a_definition_with_many_references_is_listed_once() {
    let schema = schema("type T { a: T b: T c: [T] }  type Query { t: Int }");
    assert_eq!(inbound(&schema, "T"), ["T.a", "T.b", "T.c"]);
    assert_eq!(top_level(&schema, "T"), ["T"]);
}

#[test]
fn definitions_of_other_schemas_are_rejected() {
    let sdl = "type Query { f: String }";
    let (mine, other) = (schema(sdl), schema(sdl));
    let reverse = CortenQLReverseSchema::new(&mine);
    let foreign = get(&other, "Query");
    assert!(reverse.inbound_defs(foreign).is_err());
    assert!(reverse.inbound_fields(foreign).is_err());
    assert!(reverse.referencing_top_level_defs(foreign).is_err());
    let empty = CortenQLSchema::empty();
    assert!(CortenQLReverseSchema::new(&empty).schema().is_same(&empty));
}
