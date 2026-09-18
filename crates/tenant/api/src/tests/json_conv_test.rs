// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/JsonConvTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_arbitrary::arb_ext::flatten;
use vd_shared_arbitrary::configs::GenInterfaceStubsIfNeeded;
use vd_shared_arbitrary::configs::TypenameValueWeight;
use vd_shared_arbitrary::arb_ir::object_ir;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::tests::mocks::create_schema;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_shared_mapping::ir::IR;

// Kotlin line 43
pub struct JsonConvTest {
    empty_schema: Inferred,
}

impl JsonConvTest {
    pub fn new() -> Self {
        Self { empty_schema: create_schema(todo!("translate StringTemplateExpression at Kotlin line 45").trim_indent()) }
    }

    pub fn boolean_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, Scalars::graph_ql_boolean);
        assert_eq!(IR::value::Boolean::new(true), conv("true".to_owned()));
        assert_eq!("true".to_owned(), conv.invert(IR::value::Boolean::new(true)));
    }

    pub fn boolean_arb(&self) {
        check_all(self.empty_schema, "Boolean".to_owned());
    }

    pub fn int_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, Scalars::graph_ql_int);
        assert_eq!(IR::value::Number::new(1), conv("1".to_owned()));
        assert_eq!("1".to_owned(), conv.invert(IR::value::Number::new(1)));
    }

    pub fn int_arb(&self) {
        check_all(self.empty_schema, "Int".to_owned());
    }

    pub fn byte_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, ExtendedScalars::graph_ql_byte);
        assert_eq!(IR::value::Number::new(1.to_byte()), conv("1".to_owned()));
        assert_eq!("1".to_owned(), conv.invert(IR::value::Number::new(1.to_byte())));
    }

    pub fn byte_arb(&self) {
        check_all(self.empty_schema, "Byte".to_owned());
    }

    pub fn big_decimal_simple(&self) {
        let value = BigDecimal::new("12345678901234567890.12345678901234567890".to_owned());
        let conv = JsonConv::new(self.empty_schema, ExtendedScalars::graph_ql_big_decimal);
        assert_eq!(IR::value::Number::new(value), conv(value.to_string()));
        assert_eq!(value.to_string(), conv.invert(IR::value::Number::new(value)));
        assert_eq!(IR::value::Number::new(BigDecimal::one), conv("1".to_owned()));
    }

    pub fn big_integer_simple(&self) {
        let value = BigInteger::new("123456789012345678901234567890".to_owned());
        let conv = JsonConv::new(self.empty_schema, ExtendedScalars::graph_ql_big_integer);
        assert_eq!(IR::value::Number::new(value), conv(value.to_string()));
        assert_eq!(value.to_string(), conv.invert(IR::value::Number::new(value)));
    }

    pub fn short_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, ExtendedScalars::graph_ql_short);
        assert_eq!(IR::value::Number::new(1.to_short()), conv("1".to_owned()));
        assert_eq!("1".to_owned(), conv.invert(IR::value::Number::new(1.to_short())));
    }

    pub fn short_arb(&self) {
        check_all(self.empty_schema, "Short".to_owned());
    }

    pub fn long_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, ExtendedScalars::graph_ql_long);
        assert_eq!(IR::value::Number::new(1.to_long()), conv("1".to_owned()));
        assert_eq!("1".to_owned(), conv.invert(IR::value::Number::new(1.to_long())));
    }

    pub fn long_arb(&self) {
        check_all(self.empty_schema, "Long".to_owned());
    }

    pub fn float_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, Scalars::graph_ql_float);
        assert_eq!(IR::value::Number::new(1.0), conv("1.0".to_owned()));
        assert_eq!("1.0".to_owned(), conv.invert(IR::value::Number::new(1.0)));
    }

    pub fn float_arb(&self) {
        check_all(self.empty_schema, "Float".to_owned());
    }

    pub fn string_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, Scalars::graph_ql_string);
        assert_eq!(IR::value::String::new("str".to_owned()), conv("\"str\"".to_owned()));
        assert_eq!("\"str\"".to_owned(), conv.invert(IR::value::String::new("str".to_owned())));
    }

    pub fn string_arb(&self) {
        check_all(self.empty_schema, "String".to_owned());
    }

    pub fn json_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, ExtendedScalars::json);
        assert_eq!(IR::value::String::new("[1]".to_owned()), conv("\"[1]\"".to_owned()));
        assert_eq!("\"[1]\"".to_owned(), conv.invert(IR::value::String::new("[1]".to_owned())));
    }

    pub fn json_arb(&self) {
        check_all(self.empty_schema, "JSON".to_owned());
    }

    pub fn id_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, Scalars::graph_qlid);
        assert_eq!(IR::value::String::new("id".to_owned()), conv("\"id\"".to_owned()));
        assert_eq!("\"id\"".to_owned(), conv.invert(IR::value::String::new("id".to_owned())));
    }

    pub fn id_arb(&self) {
        check_all(self.empty_schema, "ID".to_owned());
    }

    pub fn date_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, ExtendedScalars::date);
        let date = LocalDate::max;
        assert_eq!(IR::value::Time::new(date), conv(format!("\"{}\"", date)));
        assert_eq!(format!("\"{}\"", date), conv.invert(IR::value::Time::new(date)));
    }

    pub fn date_arb(&self) {
        check_all(self.empty_schema, "Date".to_owned());
    }

    pub fn date_time_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, ExtendedScalars::date_time);
        let inst = Instant::max;
        assert_eq!(IR::value::Time::new(inst), conv(format!("\"{}\"", inst)));
        assert_eq!(format!("\"{}\"", inst), conv.invert(IR::value::Time::new(inst)));
    }

    pub fn date_time_arb(&self) {
        check_all(self.empty_schema, "DateTime".to_owned());
    }

    pub fn time_simple(&self) {
        let conv = JsonConv::new(self.empty_schema, ExtendedScalars::time);
        let time = OffsetTime::max;
        assert_eq!(IR::value::Time::new(time), conv(format!("\"{}\"", time)));
        assert_eq!(format!("\"{}\"", time), conv.invert(IR::value::Time::new(time)));
    }

    pub fn time_arb(&self) {
        check_all(self.empty_schema, "Time".to_owned());
    }

    pub fn backing_data(&self) {
        let type_ = todo!("translate PostfixExpression at Kotlin line 225");
        let conv = JsonConv::new(self.empty_schema, type_);
        assert_eq!(IR::value::null, conv("{}".to_owned()));
        assert_eq!("null".to_owned(), conv.invert(IR::value::null));
        assert_eq!("null".to_owned(), conv.invert(IR::value::String::new("".to_owned())));
    }

    pub fn enum_simple(&self) {
        let schema = create_schema("enum Enum { A, B }".to_owned());
        let conv = JsonConv::new(schema, todo!("translate PostfixExpression at Kotlin line 239"));
        assert_eq!(IR::value::String::new("A".to_owned()), conv("\"A\"".to_owned()));
        assert_eq!("\"A\"".to_owned(), conv.invert(IR::value::String::new("A".to_owned())));
    }

    pub fn enum_arb(&self) {
        check_all(create_schema("enum Enum { A, B }".to_owned()), "Enum".to_owned());
    }

    pub fn list(&self) {
        let conv = JsonConv::new(self.empty_schema, GraphQLList::list(Scalars::graph_ql_int));
        let str = "[1,null,2]".to_owned();
        let ir = conv(str);
        assert_eq!(IR::value::List::new(vec![IR::value::Number::new(1), IR::value::null, IR::value::Number::new(2)]), ir);
        let str2 = conv.invert(ir);
        assert_eq!(str, str2);
    }

    pub fn non_nullable(&self) {
        let type_ = GraphQLNonNull::new(Scalars::graph_ql_int);
        let conv = JsonConv::new(self.empty_schema, type_);
        assert_eq!(IR::value::Number::new(1), conv("1".to_owned()));
        todo!("translate CallExpression at Kotlin line 274");
        todo!("translate CallExpression at Kotlin line 275");
        check_all(self.empty_schema, type_);
    }

    pub fn nullable(&self) {
        let conv = JsonConv::new(self.empty_schema, Scalars::graph_ql_int);
        assert_eq!(IR::value::null, conv("null".to_owned()));
        assert_eq!("null".to_owned(), conv.invert(IR::value::null));
    }

    pub fn input_objects(&self) {
        let schema = create_schema("input Input { x:Int }".to_owned());
        let conv = JsonConv::new(schema, todo!("translate PostfixExpression at Kotlin line 290"));
        let str = todo!("translate StringTemplateExpression at Kotlin line 292");
        let ir = conv(str);
        assert_eq!(IR::value::Object::new("Input".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 294"))), ir);
        let str2 = conv.invert(ir);
        assert_eq!(str, str2);
    }

    pub fn input_objects_unknown_fields(&self) {
        let schema = create_schema("input Input { x:Int }".to_owned());
        let conv = JsonConv::new(schema, todo!("translate PostfixExpression at Kotlin line 302"));
        assert_eq!(IR::value::Object::new("Input".to_owned(), HashMap::new()), conv(todo!("translate StringTemplateExpression at Kotlin line 305")));
        todo!("translate CallExpression at Kotlin line 308");
    }

    pub fn input_objects_add_json_type_name_field(&self) { todo!("translate CallExpression at Kotlin line 315") }

    pub fn all_schema_scalars_arb(&self) {
        let scalar_types = self.empty_schema.schema.all_types_as_list.todo!("translate CallExpression at Kotlin line 336").todo!("translate CallExpression at Kotlin line 337").todo!("translate CallExpression at Kotlin line 338");
        scalar_types.todo!("translate CallExpression at Kotlin line 343");
    }

    pub fn output_objects_simple(&self) {
        let schema = create_schema("type Obj { x:Int }".to_owned());
        let conv = JsonConv::new(schema, todo!("translate PostfixExpression at Kotlin line 351"));
        let str = todo!("translate StringTemplateExpression at Kotlin line 353");
        let ir = conv(str);
        assert_eq!(IR::value::Object::new("Obj".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 359"), todo!("translate BinaryExpression at Kotlin line 360"))), ir);
        let str2 = conv.invert(ir);
        assert_eq!(str, str2);
    }

    pub fn output_objects_unknown_fields(&self) {
        let schema = create_schema("type Obj { x:Int }".to_owned());
        let conv = JsonConv::new(schema, todo!("translate PostfixExpression at Kotlin line 372"));
        assert_eq!(IR::value::Object::new("Obj".to_owned(), HashMap::new()), conv(todo!("translate StringTemplateExpression at Kotlin line 375")));
        todo!("translate CallExpression at Kotlin line 378");
    }

    pub fn output_objects_cyclic(&self) {
        let schema = create_schema("type Obj { x:Obj }".to_owned());
        let conv = JsonConv::new(schema, todo!("translate PostfixExpression at Kotlin line 386"));
        let str = todo!("translate StringTemplateExpression at Kotlin line 388");
        let ir = conv(str);
        assert_eq!(IR::value::Object::new("Obj".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 394"), todo!("translate BinaryExpression at Kotlin line 401"))), ir);
        let str2 = conv.invert(ir);
        assert_eq!(str, str2);
    }

    pub fn output_objects_add_json_type_name_field(&self) { todo!("translate CallExpression at Kotlin line 412") }

    pub fn output_objects_with_selections_does_not_conv_unselected_fields(&self) {
        todo!("translate CallExpression at Kotlin line 432");
    }

    pub fn output_objects_with_selections_convs_aliased_fields(&self) {
        todo!("translate CallExpression at Kotlin line 453");
    }

    pub fn output_objects_with_selections_the_same_type_can_be_selected_multiple_times_with_different_selections(&self) {
        todo!("translate CallExpression at Kotlin line 476");
    }

    pub fn output_obj_with_selections_a_field_can_be_selected_multiple_times(&self) {
        todo!("translate CallExpression at Kotlin line 501");
    }

    pub fn unions(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 523").trim_indent());
        let conv = JsonConv::new(schema, todo!("translate PostfixExpression at Kotlin line 529"));
        let str = todo!("translate StringTemplateExpression at Kotlin line 531");
        let ir = conv(str);
        assert_eq!(IR::value::Object::new("A".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 536"), todo!("translate BinaryExpression at Kotlin line 536"))), ir);
        let str2 = conv.invert(ir);
        assert_eq!(str, str2);
    }

    pub fn unions_throws_when_missing___typename(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 547").trim_indent());
        let conv = JsonConv::new(schema, todo!("translate PostfixExpression at Kotlin line 552"));
        todo!("translate CallExpression at Kotlin line 554");
    }

    pub fn unions_with_selections_simple(&self) {
        todo!("translate CallExpression at Kotlin line 561");
    }

    pub fn interfaces(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 583").trim_indent());
        let conv = JsonConv::new(schema, todo!("translate PostfixExpression at Kotlin line 588"));
        let str = todo!("translate StringTemplateExpression at Kotlin line 590");
        let ir = conv(str);
        assert_eq!(IR::value::Object::new("A".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 595"), todo!("translate BinaryExpression at Kotlin line 595"))), ir);
        let str2 = conv.invert(ir);
        assert_eq!(str, str2);
    }

    pub fn interfaces_throws_when_missing___typename(&self) {
        let schema = create_schema(todo!("translate StringTemplateExpression at Kotlin line 606").trim_indent());
        let conv = JsonConv::new(schema, todo!("translate PostfixExpression at Kotlin line 611"));
        todo!("translate CallExpression at Kotlin line 613");
    }

    pub fn interfaces_with_selections_simple(&self) {
        todo!("translate CallExpression at Kotlin line 620");
    }

    pub fn roundtrips_arb_ir_for_simple_objects(&self) { todo!("translate CallExpression at Kotlin line 641") }

    pub fn roundtrips_arb_ir_for_arb_objects(&self) { todo!("translate CallExpression at Kotlin line 657") }

    fn check_all(&self, schema: EngineSchema, type_name: String) { check_all(schema, todo!("translate PostfixExpression at Kotlin line 688")) }

    fn check_all(&self, schema: EngineSchema, type_: GraphQLType) { todo!("translate CallExpression at Kotlin line 694") }
}

pub struct JsonConvTest_Fixture {
    pub sdl: String,
    pub fn_: Inferred,
    pub schema: Inferred,
}

impl JsonConvTest_Fixture {
    pub fn new(sdl: String, fn_: Inferred) -> Self {
        Self { sdl, fn_, schema: create_schema(sdl) }
    }

    pub fn graph_ql_type(&self, name: String) -> GraphQLType { todo!("translate PostfixExpression at Kotlin line 711") }

    pub fn mk_engine_selection_set(&self, selections_type: String, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet { create_engine_selection_set(SelectionsParser::parse(selections_type, selections), self.schema, variables) }
}
