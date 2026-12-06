// Ported from FilteredSchemaTest.kt and BlackBoxFilteredSchemaTest.kt
use super::*;
use super::to_document_test::all_schemas;
use crate::schema::schema_filter::SchemaFilter;
use crate::schema::viaduct_schema::{Arg, Directive, EnumValue, Field, TypeDefKind};

const SDL: &str = "
    directive @d1(a1: Int = 1) on OBJECT
    type Query { a: String }
    enum EnumKeep { A BRemove C }
    enum EnumRemove { A B }
    input InputKeep { fieldARemove: String fieldB: Int fieldC: [InputRemove]! }
    input InputRemove { fieldA: String fieldB: Int }
    interface InterfaceRemove { aRemove: EnumKeep b: EnumRemove }
    interface InterfaceKeep implements InterfaceRemove { aRemove: EnumKeep b: EnumRemove c: ObjectKeep }
    interface Interface { c: ObjectKeep }
    type ObjectKeep implements InterfaceKeep & InterfaceRemove & Interface {
        aRemove: EnumKeep b: EnumRemove c(a1: InputKeep, a2: Int = 2): ObjectKeep d: ObjectRemove
    }
    type ObjectRemove @d1 { a: String }
    union UnionKeep = ObjectKeep | ObjectRemove
    union UnionRemove = ObjectKeep | ObjectRemove
    interface AKeep { a: String }
    type OA implements AKeep { a: String }
    interface B implements AKeep { a: String }
    type OB implements B & AKeep { a: String }
    scalar String scalar Int
";
const FILTERED_SDL: &str = "
    directive @d1(a1: Int = 1) on OBJECT
    type Query { a: String }
    enum EnumKeep { A C }
    input InputKeep { fieldB: Int }
    interface InterfaceKeep { c: ObjectKeep }
    interface Interface { c: ObjectKeep }
    type ObjectKeep implements InterfaceKeep { c(a1: InputKeep, a2: Int = 2): ObjectKeep }
    union UnionKeep = ObjectKeep
    interface AKeep { a: String }
    type OA implements AKeep { a: String }
    interface B implements AKeep { a: String }
    type OB implements AKeep { a: String }
    scalar String scalar Int
";

struct KeepAll;
impl SchemaFilter for KeepAll {}

struct BySuffix;
impl SchemaFilter for BySuffix {
    fn include_type(&self, def: TypeDef<'_>) -> bool {
        !def.name().ends_with("Remove")
    }
    fn include_field(&self, field: Field<'_>) -> bool {
        !field.name().ends_with("Remove")
    }
    fn include_enum_value(&self, value: EnumValue<'_>) -> bool {
        !value.name().ends_with("Remove")
    }
    fn include_super(&self, _: TypeDef<'_>, super_interface: TypeDef<'_>) -> bool {
        super_interface.name().ends_with("Keep")
    }
}

struct Without(&'static [&'static str]);
impl SchemaFilter for Without {
    fn include_type(&self, def: TypeDef<'_>) -> bool {
        !self.0.contains(&def.name())
    }
    fn include_field_arg(&self, arg: Arg<'_>) -> bool {
        !self.0.contains(&arg.name())
    }
    fn include_directive(&self, directive: Directive<'_>) -> bool {
        !self.0.contains(&directive.name())
    }
}
fn filter(schema: &ViaductSchema, filter: &dyn SchemaFilter) -> Result<ViaductSchema, Throwable> {
    schema.filter(filter, SchemaInvariantOptions::default())
}

#[test]
fn keeping_everything_changes_nothing() {
    for sdl in all_schemas().into_iter().chain([SDL.into()]) {
        let schema = schema(&sdl);
        assert_eq!(schema.data(), filter(&schema, &KeepAll).unwrap().data(), "{sdl}");
    }
}

#[test]
fn parts_and_what_refers_to_them_are_removed() {
    let filtered = filter(&schema(SDL), &BySuffix).unwrap();
    assert_eq!(schema(FILTERED_SDL).data(), filtered.data());
    assert_eq!(["OA", "OB"][..], names(get(&filtered, "AKeep").possible_object_types()));
    assert!(get(&filtered, "B").possible_object_types().is_empty());
}

#[test]
fn types_may_only_become_empty_if_allowed() {
    struct OnlyInputFields;
    impl SchemaFilter for OnlyInputFields {
        fn include_field(&self, field: Field<'_>) -> bool {
            field.containing_def().kind() == TypeDefKind::Input
        }
    }
    let error = filter(&schema(SDL), &OnlyInputFields).unwrap_err().to_string();
    assert!(error.contains("FilteredSchema failed the following invariant checks"), "{error}");
    assert!(error.contains("OBJECT_FIELDS_NOT_EMPTY"), "{error}");
    let options = SchemaInvariantOptions { allow_empty_types: true };
    let filtered = schema(SDL).filter(&OnlyInputFields, options).unwrap();
    assert_eq!(0, get(&filtered, "Query").fields().count());
}

#[test]
fn fields_stay_without_their_arguments() {
    let args = |without| {
        let filtered = filter(&schema(SDL), &Without(without)).unwrap();
        names(get(&filtered, "ObjectKeep").field("c").unwrap().args()).join(" ")
    };
    assert_eq!("a2", args(&["a1"]));
    assert_eq!("", args(&["a1", "a2"]));
}

#[test]
fn never_has_args_follows_the_filtered_schema() {
    let schema = schema(
        "interface A { x: String y: String }
        type Query implements A { x: String y: String }
        type HiddenObject implements A { x(arg: Int): String y: String }
        interface HiddenInterface implements A { x: String y(arg: Int): String }
        scalar String scalar Int",
    );
    let has_args = |schema: &ViaductSchema| {
        ["x", "y"].map(|name| !get(schema, "A").field(name).unwrap().never_has_args())
    };
    assert_eq!([true, true], has_args(&schema));
    for without in [&["HiddenObject", "HiddenInterface"][..], &["arg"]] {
        assert_eq!([false, false], has_args(&filter(&schema, &Without(without)).unwrap()));
    }
}

#[test]
fn what_stays_cannot_refer_to_what_is_removed() {
    let error = |without| filter(&schema(SDL), &Without(without)).unwrap_err().to_string();
    assert_eq!("IllegalStateException: Type not found: InputKeep", error(&["InputKeep"]));
    assert_eq!("IllegalStateException: Directive @d1 not found in schema.", error(&["d1"]));
}

#[test]
fn root_types_can_be_removed() {
    let schema = schema("type Query { a: String } type Mutation { a: String } scalar String");
    let filtered = filter(&schema, &Without(&["Mutation"])).unwrap();
    assert!(filtered.query_type().is_some() && filtered.mutation_type().is_none());
}

#[test]
fn interfaces_can_be_removed_without_their_objects() {
    let filtered = filter(&schema(SDL), &Without(&["AKeep"])).unwrap();
    assert_eq!(["B"][..], names(get(&filtered, "OB").supers()));
    assert_eq!(0, get(&filtered, "OA").supers().count());
}
