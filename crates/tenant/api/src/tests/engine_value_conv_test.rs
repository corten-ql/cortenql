// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/EngineValueConvTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_arbitrary::configs::GenInterfaceStubsIfNeeded;
use vd_shared_arbitrary::configs::TypenameValueWeight;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::resolved_engine_object_data::ResolvedEngineObjectData;
use vd_engine_api::tests::extensions::engine_objects_are_equivalent;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::tests::mocks::create_schema;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::ir::IR;

// Kotlin line 40
pub struct EngineValueConvTest {
    empty_schema: EngineSchema,
}

impl EngineValueConvTest {
    pub fn new() -> Self {
        Self { empty_schema: create_schema("extend type Query { x:Int }".to_owned()) }
    }

    pub fn roundtrips_arbitrary_ir_for_arbitrary_schemas(&self) { todo!("translate CallExpression at Kotlin line 45") }

    pub fn non_null(&self) {
        let conv = EngineValueConv::new(self.empty_schema, GraphQLNonNull::non_null(Scalars::graph_ql_int), None);
        assert_roundtrip(conv, 1, IR::value::Number::new(1));
        todo!("translate CallExpression at Kotlin line 96");
        todo!("translate CallExpression at Kotlin line 99");
    }

    pub fn nullable(&self) {
        let conv = EngineValueConv::new(self.empty_schema, Scalars::graph_ql_int, None);
        assert_roundtrip(conv, None, IR::value::null);
    }

    pub fn list(&self) {
        let conv = EngineValueConv::new(self.empty_schema, GraphQLList::new(Scalars::graph_ql_int), None);
        assert_roundtrip(conv, vec![1, 2], IR::value::List::new(vec![IR::value::Number::new(1), IR::value::Number::new(2)]));
    }

    pub fn byte_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, ExtendedScalars::graph_ql_byte, None);
        assert_roundtrip(conv, 1.to_byte(), IR::value::Number::new(1.to_byte()));
    }

    pub fn big_decimal_simple(&self) {
        let value = BigDecimal::new("12345678901234567890.12345678901234567890".to_owned());
        let conv = EngineValueConv::new(self.empty_schema, ExtendedScalars::graph_ql_big_decimal, None);
        assert_roundtrip(conv, value, IR::value::Number::new(value));
    }

    pub fn big_integer_simple(&self) {
        let value = BigInteger::new("123456789012345678901234567890".to_owned());
        let conv = EngineValueConv::new(self.empty_schema, ExtendedScalars::graph_ql_big_integer, None);
        assert_roundtrip(conv, value, IR::value::Number::new(value));
    }

    pub fn short_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, ExtendedScalars::graph_ql_short, None);
        assert_roundtrip(conv, 1.to_short(), IR::value::Number::new(1.to_short()));
    }

    pub fn int_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, Scalars::graph_ql_int, None);
        assert_roundtrip(conv, 1, IR::value::Number::new(1));
    }

    pub fn long_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, ExtendedScalars::graph_ql_long, None);
        assert_roundtrip(conv, 1i64, IR::value::Number::new(1i64));
    }

    pub fn float_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, Scalars::graph_ql_float, None);
        assert_roundtrip(conv, 1.0, IR::value::Number::new(1.0));
    }

    pub fn date_time_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, ExtendedScalars::date_time, None);
        assert_roundtrip(conv, Instant::max, IR::value::Time::new(Instant::max));
    }

    pub fn date_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, ExtendedScalars::date, None);
        assert_roundtrip(conv, LocalDate::max, IR::value::Time::new(LocalDate::max));
    }

    pub fn time_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, ExtendedScalars::time, None);
        assert_roundtrip(conv, OffsetTime::max, IR::value::Time::new(OffsetTime::max));
    }

    pub fn boolean_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, Scalars::graph_ql_boolean, None);
        assert_roundtrip(conv, true, IR::value::Boolean::new(true));
    }

    pub fn string_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, Scalars::graph_ql_string, None);
        assert_roundtrip(conv, "1".to_owned(), IR::value::String::new("1".to_owned()));
    }

    pub fn id_simple(&self) {
        let conv = EngineValueConv::new(self.empty_schema, Scalars::graph_qlid, None);
        assert_roundtrip(conv, "1".to_owned(), IR::value::String::new("1".to_owned()));
    }

    pub fn json(&self) {
        let conv = EngineValueConv::json;
        assert_roundtrip(conv, None, IR::value::String::new("null".to_owned()));
        assert_roundtrip(conv, 1, IR::value::String::new("1".to_owned()));
        assert_roundtrip(conv, "str".to_owned(), IR::value::String::new("\"str\"".to_owned()));
        assert_roundtrip(conv, vec![1, 2], IR::value::String::new("[1,2]".to_owned()));
        assert_roundtrip(conv, map_of(todo!("translate BinaryExpression at Kotlin line 215")), IR::value::String::new("{\"foo\":1}".to_owned()));
    }

    pub fn enum_simple(&self) {
        let schema = create_schema("enum E { A, B }".to_owned());
        let conv = EngineValueConv::new(schema, todo!("translate PostfixExpression at Kotlin line 221"), None);
        assert_roundtrip(conv, "A".to_owned(), IR::value::String::new("A".to_owned()));
        assert_roundtrip(conv, "Unknown".to_owned(), IR::value::String::new("Unknown".to_owned()));
    }

    pub fn input_object_simple(&self) {
        let schema = create_schema("input Inp { x:Int }".to_owned());
        let conv = EngineValueConv::new(schema, todo!("translate PostfixExpression at Kotlin line 232"), None);
        assert_roundtrip(conv, map_of(todo!("translate BinaryExpression at Kotlin line 236")), IR::value::Object::new("Inp".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 237"))));
    }

    pub fn input_object_cyclic(&self) {
        let schema = create_schema("input Inp { inp:Inp }".to_owned());
        let conv = EngineValueConv::new(schema, todo!("translate PostfixExpression at Kotlin line 244"), None);
        assert_roundtrip(conv, map_of(todo!("translate BinaryExpression at Kotlin line 248")), IR::value::Object::new("Inp".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 251"))));
    }

    pub fn object_simple(&self) {
        let schema = create_schema("type Obj { x:Int }".to_owned());
        let obj = schema.schema.get_object_type("Obj".to_owned());
        let conv = EngineValueConv::new(schema, todo!("translate PostfixExpression at Kotlin line 260"), None);
        assert_roundtrip(conv, ResolvedEngineObjectData::new(obj, map_of(todo!("translate BinaryExpression at Kotlin line 264"))), IR::value::Object::new("Obj".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 265"))));
    }

    pub fn object___typename(&self) {
        let schema = create_schema("type Obj { x:Int }".to_owned());
        let obj = schema.schema.get_object_type("Obj".to_owned());
        let conv = EngineValueConv::new(schema, schema.schema.get_object_type("Obj".to_owned()), None);
        assert_roundtrip(conv, ResolvedEngineObjectData::new(obj, map_of(todo!("translate BinaryExpression at Kotlin line 277"))), IR::value::Object::new("Obj".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 278"))));
    }

    pub fn object_cyclic(&self) {
        let schema = create_schema("type Obj { obj:Obj }".to_owned());
        let obj = schema.schema.get_object_type("Obj".to_owned());
        let conv = EngineValueConv::new(schema, obj, None);
        assert_roundtrip(conv, ResolvedEngineObjectData::new(obj, map_of(todo!("translate BinaryExpression at Kotlin line 292"))), IR::value::Object::new("Obj".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 296"))));
    }

    pub fn object_with_selections_simple(&self) {
        let schema = create_schema("type Obj { x:Int }".to_owned());
        let obj = schema.schema.get_object_type("Obj".to_owned());
        let conv = EngineValueConv::new(schema, obj, mk_engine_selection_set(schema, "Obj".to_owned(), "a:x".to_owned()));
        assert_roundtrip(conv, ResolvedEngineObjectData::new(obj, map_of(todo!("translate BinaryExpression at Kotlin line 313"))), IR::value::Object::new("Obj".to_owned(), todo!("translate BinaryExpression at Kotlin line 314")));
    }

    pub fn object_with_selections_the_same_type_can_be_selected_multiple_times_with_different_selections(&self) {
        let schema = create_schema("type Obj { x:Int, obj:Obj }".to_owned());
        let obj = schema.schema.get_object_type("Obj".to_owned());
        let conv = EngineValueConv::new(schema, obj, mk_engine_selection_set(schema, "Obj".to_owned(), "a:x, obj { b:x }".to_owned()));
        assert_roundtrip(conv, ResolvedEngineObjectData::new(obj, map_of(todo!("translate BinaryExpression at Kotlin line 337"), todo!("translate BinaryExpression at Kotlin line 338"))), IR::value::Object::new("Obj".to_owned(), todo!("translate BinaryExpression at Kotlin line 346"), todo!("translate BinaryExpression at Kotlin line 347")));
    }

    pub fn object_with_selections_a_field_can_be_selected_multiple_times(&self) {
        let schema = create_schema("type Obj { x:Int }".to_owned());
        let obj = schema.schema.get_object_type("Obj".to_owned());
        let conv = EngineValueConv::new(schema, obj, mk_engine_selection_set(schema, "Obj".to_owned(), "a:x, b:x".to_owned()));
        assert_roundtrip(conv, ResolvedEngineObjectData::new(obj, map_of(todo!("translate BinaryExpression at Kotlin line 360"), todo!("translate BinaryExpression at Kotlin line 360"))), IR::value::Object::new("Obj".to_owned(), todo!("translate BinaryExpression at Kotlin line 361"), todo!("translate BinaryExpression at Kotlin line 361")));
    }

    pub fn union_simple(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 368").trim_indent());
        let obj = schema.schema.get_object_type("Obj".to_owned());
        let conv = EngineValueConv::new(schema, todo!("translate PostfixExpression at Kotlin line 374"), None);
        assert_roundtrip(conv, ResolvedEngineObjectData::new(obj, map_of(todo!("translate BinaryExpression at Kotlin line 380"), todo!("translate BinaryExpression at Kotlin line 380"))), IR::value::Object::new("Obj".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 385"), todo!("translate BinaryExpression at Kotlin line 386"))));
    }

    pub fn interface_simple(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 395").trim_indent());
        let obj = schema.schema.get_object_type("Obj".to_owned());
        let conv = EngineValueConv::new(schema, todo!("translate PostfixExpression at Kotlin line 401"), None);
        assert_roundtrip(conv, ResolvedEngineObjectData::new(obj, map_of(todo!("translate BinaryExpression at Kotlin line 407"), todo!("translate BinaryExpression at Kotlin line 407"))), IR::value::Object::new("Obj".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 412"), todo!("translate BinaryExpression at Kotlin line 413"))));
    }
}

// Kotlin line 420
pub fn assert_roundtrip<From, To>(conv: Conv<From, To>, from: From, to: To) {
    assert_eq!(to, conv(from));
    assert!(values_equal(from, conv.invert(to)));
}

// Kotlin line 429
pub fn values_equal(a: Option<KotlinAny>, b: Option<KotlinAny>) -> bool { todo!("translate WhenExpression at Kotlin line 433") }

// Kotlin line 440
fn mk_engine_selection_set(schema: EngineSchema, selections_type: String, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet { create_engine_selection_set(SelectionsParser::parse(selections_type, selections), schema, variables) }
