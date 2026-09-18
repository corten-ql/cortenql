// Draft only. Source core/tenant/api/src/test/kotlin/viaduct/api/internal/DefaultGRTConvFactoryTest.kt
use std::collections::{HashMap, HashSet};
use crate::global_id::GlobalID;
use crate::tests::execution_context_mocks::MockInternalContext;
use crate::tests::execution_context_mocks::execution_context;
use crate::tests::mocks::test_global_id;
use crate::tests::api_test_schema::ApiTestSchema;
use vd_shared_arbitrary::config::Config;
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_shared_arbitrary::configs::InputObjectValueWeight;
use vd_shared_arbitrary::configs::OutputObjectValueWeight;
use vd_shared_arbitrary::configs::TypenameValueWeight;
use vd_shared_arbitrary::arb_ir::object_ir;
use vd_engine_api::coordinate::Coordinate;
use vd_engine_api::engine_object_data::EngineObjectData;
use vd_engine_api::engine_schema::EngineSchema;
use vd_engine_api::engine_selection_set::EngineSelectionSet;
use vd_engine_api::tests::extensions::engine_objects_are_equivalent;
use vd_engine_api::coordinate::gj;
use vd_engine_api::tests::mocks::create_engine_selection_set;
use vd_engine_api::selections_parser::SelectionsParser;
use vd_shared_errors::exceptions::TenantUsageException;
use vd_shared_mapping::conv::Conv;
use vd_shared_mapping::ir::IR;

// Kotlin line 54
pub struct DefaultGRTConvFactoryTest {
    factory: Inferred,
    schema: Inferred,
    internal_context: Inferred,
    execution_context: Inferred,
}

impl DefaultGRTConvFactoryTest {
    pub fn new() -> Self {
        Self { factory: DefaultGRTConvFactory, schema: ApiTestSchema::schema, internal_context: MockInternalContext::create(self.schema, "viaduct.api.testschema".to_owned()), execution_context: self.internal_context.execution_context }
    }

    pub fn id_id_field_of_node_implementation_is_a_global_id(&self) {
        assert!(self.schema.type_as("O1".to_owned()).interfaces.todo!("translate CallExpression at Kotlin line 63"));
        assert_roundtrip(self.factory.create_for_output_field(self.internal_context, self.schema.field(todo!("translate BinaryExpression at Kotlin line 68")), self.schema.type_as("O1".to_owned()), None), GlobalID::new(O1::reflection, "foo".to_owned()), IR::value::String::new(O1::reflection::test_global_id("foo".to_owned())));
    }

    pub fn id_id_field_of_non_node_type_is_a_string(&self) {
        assert_roundtrip(self.factory.create_for_output_field(self.internal_context, self.schema.field(todo!("translate BinaryExpression at Kotlin line 82")), self.schema.type_as("ObjectWithGlobalIds".to_owned()), None), "foo".to_owned(), IR::value::String::new("foo".to_owned()));
    }

    pub fn id_id_typed_object_field_with_id_of_directive_is_a_global_id(&self) {
        assert_roundtrip(self.factory.create_for_output_field(self.internal_context, self.schema.field(todo!("translate BinaryExpression at Kotlin line 96")), self.schema.type_as("ObjectWithGlobalIds".to_owned()), None), "foo".to_owned(), IR::value::String::new("foo".to_owned()));
    }

    pub fn id_list_id_typed_object_field_is_a_list_of_string(&self) {
        assert_roundtrip(self.factory.create_for_output_field(self.internal_context, self.schema.field(todo!("translate BinaryExpression at Kotlin line 110")), self.schema.type_as("ObjectWithGlobalIds".to_owned()), None), vec!["foo".to_owned()], IR::value::List::new(vec![IR::value::String::new("foo".to_owned())]));
    }

    pub fn id_list_id_typed_object_field_with_id_of_directive_is_a_list_of_global_id(&self) {
        assert_roundtrip(self.factory.create_for_output_field(self.internal_context, self.schema.field(todo!("translate BinaryExpression at Kotlin line 124")), self.schema.type_as("ObjectWithGlobalIds".to_owned()), None), vec![GlobalID::new(TestUser::reflection, "foo".to_owned()), GlobalID::new(TestUser::reflection, "bar".to_owned())], IR::value::List::new(vec![IR::value::String::new(TestUser::reflection::test_global_id("foo".to_owned())), IR::value::String::new(TestUser::reflection::test_global_id("bar".to_owned()))]));
    }

    pub fn id_id_field_of_input_type_is_a_string(&self) {
        assert_roundtrip(self.factory.create_for_input_field(self.internal_context, self.schema.input_field(todo!("translate BinaryExpression at Kotlin line 141"))), "foo".to_owned(), IR::value::String::new("foo".to_owned()));
    }

    pub fn id_id_field_of_input_type_with_id_of_directive_is_a_global_id(&self) {
        assert_roundtrip(self.factory.create_for_input_field(self.internal_context, self.schema.input_field(todo!("translate BinaryExpression at Kotlin line 150"))), GlobalID::new(TestUser::reflection, "foo".to_owned()), IR::value::String::new(TestUser::reflection::test_global_id("foo".to_owned())));
    }

    pub fn id_list_id_typed_input_field_with_id_of_directive_is_a_global_id(&self) {
        assert_roundtrip(self.factory.create_for_input_field(self.internal_context, self.schema.input_field(todo!("translate BinaryExpression at Kotlin line 159"))), vec![GlobalID::new(O1::reflection, "foo".to_owned()), GlobalID::new(O1::reflection, "bar".to_owned())], IR::value::List::new(vec![IR::value::String::new(O1::reflection::test_global_id("foo".to_owned())), IR::value::String::new(O1::reflection::test_global_id("bar".to_owned()))]));
    }

    pub fn scalars_arb(&self) { todo!("translate CallExpression at Kotlin line 175") }

    pub fn input_obj_empty(&self) {
        assert_roundtrip(self.factory.create(self.internal_context, self.schema.type_("Input2".to_owned())), Input2::Builder::new(self.execution_context)::build(), IR::value::Object::new("Input2".to_owned(), HashMap::new()));
    }

    pub fn input_obj_simple(&self) {
        assert_roundtrip(self.factory.create(self.internal_context, self.schema.type_("Input2".to_owned())), Input2::Builder::new(self.execution_context)::string_field("str".to_owned())::build(), IR::value::Object::new("Input2".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 200"))));
    }

    pub fn input_obj_unset_defaults_are_not_materialized(&self) {
        assert_roundtrip(self.factory.create(self.internal_context, self.schema.type_("Input3".to_owned())), Input3::Builder::new(self.execution_context)::build(), IR::value::Object::new("Input3".to_owned(), HashMap::new()));
    }

    pub fn input_obj_nested(&self) {
        let inp = assert_roundtrip(self.factory.create(self.internal_context, self.schema.type_("Input3".to_owned())), Input3::Builder::new(self.execution_context)::input_field(Input2::Builder::new(self.execution_context)::string_field("str".to_owned())::build())::build(), IR::value::Object::new("Input3".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 230"))));
        assert_eq!("str".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 238"));
    }

    pub fn input_obj_arb(&self) { todo!("translate CallExpression at Kotlin line 243") }

    pub fn output_obj_empty(&self) {
        assert_roundtrip(self.factory.create(self.internal_context, self.schema.type_("TestType".to_owned())), TestType::Builder::new(self.execution_context)::build(), IR::value::Object::new("TestType".to_owned(), HashMap::new()));
    }

    pub fn output_obj_simple(&self) {
        assert_roundtrip(self.factory.create(self.internal_context, self.schema.type_("TestType".to_owned())), TestType::Builder::new(self.execution_context)::id("foo".to_owned())::build(), IR::value::Object::new("TestType".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 269"))));
    }

    pub fn output_obj_nested(&self) { todo!("translate CallExpression at Kotlin line 276") }

    pub fn output_obj_unset_non_nullable_fields(&self) { todo!("translate CallExpression at Kotlin line 302") }

    pub fn output_obj_argumented_field(&self) { todo!("translate CallExpression at Kotlin line 318") }

    pub fn output_obj_abstract_typed_fields(&self) { todo!("translate CallExpression at Kotlin line 334") }

    pub fn output_obj_arb(&self) { todo!("translate CallExpression at Kotlin line 355") }

    pub fn output_obj_with_selections_handles_nested_selections(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("O1".to_owned()), mk_engine_selection_set("O1".to_owned(), todo!("translate StringTemplateExpression at Kotlin line 379").trim_indent()));
        assert_roundtrip(conv, O1::Builder::new(self.execution_context)::put_with_alias("objectField".to_owned(), "obj".to_owned(), O2::Builder::new(self.execution_context)::put_with_alias("id".to_owned(), "y".to_owned(), GlobalID::new(O2::reflection, "1".to_owned()))::build())::build(), IR::value::Object::new("O1".to_owned(), todo!("translate BinaryExpression at Kotlin line 400")));
    }

    pub fn output_obj_with_selections_the_same_type_can_be_selected_multiple_times_with_different_selections(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("RecursiveObject".to_owned()), mk_engine_selection_set("RecursiveObject".to_owned(), "x:int, nested { y:int }".to_owned()), KeyMapping::field_name_to_selection);
        assert_roundtrip(conv, RecursiveObject::Builder::new(self.execution_context)::int(1)::nested(RecursiveObject::Builder::new(self.execution_context)::int(2)::build())::build(), IR::value::Object::new("RecursiveObject".to_owned(), todo!("translate BinaryExpression at Kotlin line 430"), todo!("translate BinaryExpression at Kotlin line 431")));
    }

    pub fn output_obj_with_selections_a_field_can_be_selected_multiple_times(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("O2".to_owned()), mk_engine_selection_set("O2".to_owned(), "a:intField, b:intField".to_owned()));
        assert_roundtrip(conv, O2::Builder::new(self.execution_context)::put_with_alias("intField".to_owned(), "a".to_owned(), 1)::put_with_alias("intField".to_owned(), "b".to_owned(), 2)::build(), IR::value::Object::new("O2".to_owned(), todo!("translate BinaryExpression at Kotlin line 457"), todo!("translate BinaryExpression at Kotlin line 458")));
    }

    pub fn output_obj_key_mapping_field_name_to_field_name(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("O2".to_owned()), mk_engine_selection_set("O2".to_owned(), "x:intField".to_owned()), KeyMapping::field_name_to_field_name);
        let grt = O2::Builder::new(self.execution_context)::int_field(1)::build();
        let ir = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 475");
        assert_eq!(set_of("intField".to_owned()), ir.fields.keys);
    }

    pub fn output_obj_key_mapping_selection_to_selection(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("O2".to_owned()), mk_engine_selection_set("O2".to_owned(), "x:intField".to_owned()), KeyMapping::selection_to_selection);
        let grt = O2::Builder::new(self.execution_context)::put_with_alias("intField".to_owned(), "x".to_owned(), 1)::build();
        let ir = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 493");
        assert_eq!(set_of("x".to_owned()), ir.fields.keys);
    }

    pub fn output_obj_key_mapping_field_name_to_selection(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("O2".to_owned()), mk_engine_selection_set("O2".to_owned(), "x:intField".to_owned()), KeyMapping::field_name_to_selection);
        let grt = O2::Builder::new(self.execution_context)::int_field(1)::build();
        let ir = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 509");
        assert_eq!(set_of("x".to_owned()), ir.fields.keys);
    }

    pub fn interface_simple(&self) {
        assert_roundtrip(self.factory.create(self.internal_context, self.schema.type_("I0".to_owned())), I1::Builder::new(self.execution_context)::common_field("str".to_owned())::build(), IR::value::Object::new("I1".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 521"))));
    }

    pub fn interface_with_selections_simple(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("I0".to_owned()), mk_engine_selection_set("I0".to_owned(), "x:commonField".to_owned()), KeyMapping::field_name_to_selection);
        assert_roundtrip(conv, I1::Builder::new(self.execution_context)::common_field("str".to_owned())::build(), IR::value::Object::new("I1".to_owned(), todo!("translate BinaryExpression at Kotlin line 539")));
    }

    pub fn union_simple(&self) {
        assert_roundtrip(self.factory.create(self.internal_context, self.schema.type_("U1".to_owned())), I1::Builder::new(self.execution_context)::common_field("str".to_owned())::build(), IR::value::Object::new("I1".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 552"))));
    }

    pub fn union_with_selections_simple(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("U1".to_owned()), mk_engine_selection_set("U1".to_owned(), "... on I1 { x:commonField }".to_owned()), KeyMapping::field_name_to_selection);
        assert_roundtrip(conv, I1::Builder::new(self.execution_context)::common_field("str".to_owned())::build(), IR::value::Object::new("I1".to_owned(), todo!("translate BinaryExpression at Kotlin line 570")));
    }

    pub fn enum_simple(&self) {
        assert_roundtrip(self.factory.create(self.internal_context, self.schema.type_("E1".to_owned())), E1::a, IR::value::String::new("A".to_owned()));
    }

    pub fn enum_arb(&self) { todo!("translate CallExpression at Kotlin line 586") }

    pub fn mutually_recursive_types_roundtrip(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("O1".to_owned()), None, KeyMapping::field_name_to_field_name);
        assert_roundtrip(conv, O1::Builder::new(self.execution_context)::object_field(O2::Builder::new(self.execution_context)::int_field(42)::object_field(O1::Builder::new(self.execution_context)::string_field("leaf".to_owned())::build())::build())::build(), IR::value::Object::new("O1".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 637"))));
    }

    pub fn self_recursive_type_roundtrip(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("RecursiveObject".to_owned()), None, KeyMapping::field_name_to_field_name);
        assert_roundtrip(conv, RecursiveObject::Builder::new(self.execution_context)::int(1)::nested(RecursiveObject::Builder::new(self.execution_context)::int(2)::nested(RecursiveObject::Builder::new(self.execution_context)::int(3)::build())::build())::build(), IR::value::Object::new("RecursiveObject".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 679"), todo!("translate BinaryExpression at Kotlin line 680"))));
    }

    pub fn interface_field_in_nested_position_roundtrip(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("O1".to_owned()), None, KeyMapping::field_name_to_field_name);
        assert_roundtrip(conv, O1::Builder::new(self.execution_context)::interface_field(I1::Builder::new(self.execution_context)::common_field("hello".to_owned())::build())::build(), IR::value::Object::new("O1".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 716"))));
    }

    pub fn union_field_in_nested_position_roundtrip(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("HasAbstractField".to_owned()), None, KeyMapping::field_name_to_field_name);
        assert_roundtrip(conv, HasAbstractField::Builder::new(self.execution_context)::u2(Concrete::Builder::new(self.execution_context)::x(99)::build())::build(), IR::value::Object::new("HasAbstractField".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 742"))));
    }

    pub fn enum_field_in_nested_position_unbounded_roundtrip(&self) {
        let conv = self.factory.create(self.internal_context, self.schema.type_("O1".to_owned()), None, KeyMapping::field_name_to_field_name);
        assert_roundtrip(conv, O1::Builder::new(self.execution_context)::enum_field(E1::b)::build(), IR::value::Object::new("O1".to_owned(), map_of(todo!("translate BinaryExpression at Kotlin line 767"))));
    }

    pub fn engine_path_equivalence_grt_conv_and_engine_value_conv_produce_same_ir(&self) { todo!("translate CallExpression at Kotlin line 774") }

    fn assert_roundtrip<From, To>(&self, conv: Conv<Option<KotlinAny>, To>, from: From, expected_to: To) -> From {
        let to = conv(from);
        assert_eq!(expected_to, to);
        let from2 = conv.invert(to);
        if todo!("translate IsExpression at Kotlin line 800") {
            todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 801");
            assert_eq!(from.java_class, from2.java_class);
            assert!(engine_objects_are_equivalent(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 805"), todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 806")));
        } else {
            assert_eq!(from, from2);
        };
        todo!("translate AnnotatedExpression at Kotlin line 814");
    }

    fn type_(&self, name: String) -> GraphQLType { type_as(name) }

    fn type_as<T>(&self, name: String) -> T { todo!("translate PostfixExpression at Kotlin line 820") }

    fn field(&self, coord: Coordinate) -> GraphQLFieldDefinition { self.schema.get_field_definition(coord.gj) }

    fn input_field(&self, coord: Coordinate) -> GraphQLInputObjectField { type_as(coord.first).get_field(coord.second) }

    fn mk_engine_selection_set(&self, selections_type: String, selections: String, variables: HashMap<String, Option<KotlinAny>>) -> EngineSelectionSet { create_engine_selection_set(SelectionsParser::parse(selections_type, selections), self.schema, variables) }
}
