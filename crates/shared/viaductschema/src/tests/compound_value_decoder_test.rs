// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/binary/CompoundValueDecoderTest.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 10
pub struct CompoundValueDecoderTest {

}

impl CompoundValueDecoderTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn empty_list_round_trips_correctly(&self) {
        let empty_list = ListConstant::new(1, vec![]);
        let tripper = ConstantsRoundTripper::new(vec![empty_list]);
        let result = tripper.decode_compound(empty_list);
        assert(todo!("translate IsExpression at Kotlin line 111"));
        assert_eq!(0, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 112")).len());
    }

    pub fn empty_object_round_trips_correctly(&self) {
        let empty_obj = InputObjectConstant::new(1, HashMap::new());
        let tripper = ConstantsRoundTripper::new(vec![empty_obj]);
        let result = tripper.decode_compound(empty_obj);
        assert(todo!("translate IsExpression at Kotlin line 121"));
        assert_eq!(0, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 122")).len());
    }

    pub fn simple_list_of_integers_round_trips_correctly(&self) {
        let array_value = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned()), ViaductSchema::int_literal::of("2".to_owned()), ViaductSchema::int_literal::of("3".to_owned())]);
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 138");
        let tripper = ConstantsRoundTripper::new(vec![converted]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(array_value, result);
    }

    pub fn list_with_null_elements_round_trips_correctly(&self) {
        let array_value = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned()), ViaductSchema::null, ViaductSchema::int_literal::of("3".to_owned())]);
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 155");
        let tripper = ConstantsRoundTripper::new(vec![converted]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(array_value, result);
    }

    pub fn single_element_list_round_trips_correctly(&self) {
        let array_value = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("42".to_owned())]);
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 166");
        let tripper = ConstantsRoundTripper::new(vec![converted]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(array_value, result);
    }

    pub fn nested_list_of_integers_round_trips_correctly(&self) {
        let inner_array1 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned()), ViaductSchema::int_literal::of("2".to_owned())]);
        let inner_array2 = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("3".to_owned()), ViaductSchema::int_literal::of("4".to_owned())]);
        let outer_array = ViaductSchema::list_literal::of(vec![inner_array1, inner_array2]);
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 188");
        let tripper = ConstantsRoundTripper::new(vec![converted]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(outer_array, result);
    }

    pub fn simple_input_object_round_trips_correctly(&self) {
        let object_value = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 204"), todo!("translate BinaryExpression at Kotlin line 205")));
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 208");
        let tripper = ConstantsRoundTripper::new(vec![converted], vec!["x".to_owned(), "y".to_owned()]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(object_value, result);
    }

    pub fn single_field_input_object_round_trips_correctly(&self) {
        let object_value = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 219")));
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 221");
        let tripper = ConstantsRoundTripper::new(vec![converted], vec!["x".to_owned()]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(object_value, result);
    }

    pub fn nested_input_object_round_trips_correctly(&self) {
        let simple_object_value = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 237"), todo!("translate BinaryExpression at Kotlin line 238")));
        let nested_object_value = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 243"), todo!("translate BinaryExpression at Kotlin line 244")));
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 247");
        let tripper = ConstantsRoundTripper::new(vec![converted], vec!["x".to_owned(), "y".to_owned(), "simple".to_owned(), "name".to_owned()]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(nested_object_value, result);
    }

    pub fn input_object_with_list_field_round_trips_correctly(&self) {
        let items_array = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned()), ViaductSchema::int_literal::of("2".to_owned())]);
        let object_value = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 265")));
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 267");
        let tripper = ConstantsRoundTripper::new(vec![converted], vec!["items".to_owned()]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(object_value, result);
    }

    pub fn list_of_input_objects_round_trips_correctly(&self) {
        let obj1 = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 277")));
        let obj2 = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 278")));
        let list_value = ViaductSchema::list_literal::of(vec![obj1, obj2]);
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 281");
        let tripper = ConstantsRoundTripper::new(vec![converted], vec!["name".to_owned()]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(list_value, result);
    }

    pub fn boolean_values_in_list_round_trip_correctly(&self) {
        let array_value = ViaductSchema::list_literal::of(vec![ViaductSchema::true_, ViaductSchema::false_]);
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 294");
        let tripper = ConstantsRoundTripper::new(vec![converted]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(array_value, result);
    }

    pub fn complex_input_with_lists_and_objects_round_trips_correctly(&self) {
        let inner_object = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 307"), todo!("translate BinaryExpression at Kotlin line 308")));
        let nested_object = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 314"), todo!("translate BinaryExpression at Kotlin line 315")));
        let items_array = ViaductSchema::list_literal::of(vec![ViaductSchema::int_literal::of("1".to_owned()), ViaductSchema::int_literal::of("2".to_owned())]);
        let complex_object = ViaductSchema::object_literal::of(map_of(todo!("translate BinaryExpression at Kotlin line 328"), todo!("translate BinaryExpression at Kotlin line 329")));
        let converted = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 333");
        let tripper = ConstantsRoundTripper::new(vec![converted], vec!["x".to_owned(), "y".to_owned(), "simple".to_owned(), "name".to_owned(), "nested".to_owned(), "items".to_owned()]);
        let result = tripper.decode_compound(converted);
        assert_values_equal(complex_object, result);
    }

    fn assert_values_equal(&self, expected: Literal, actual: Literal) {
        todo!("translate WhenExpression at Kotlin line 355");
    }
}

pub struct CompoundValueDecoderTest_ConstantsRoundTripper {
    pub values: Vec<Option<KotlinAny>>,
    pub identifier_names: Vec<String>,
    encoder: ConstantsEncoder,
    decoder: ConstantsDecoder,
    simple_constant_count: i32,
}

impl CompoundValueDecoderTest_ConstantsRoundTripper {
    pub fn new(values: Vec<Option<KotlinAny>>, identifier_names: Vec<String>) -> Self {
        Self { values, identifier_names, encoder: todo!("derive property at Kotlin line 31"), decoder: todo!("derive property at Kotlin line 32"), simple_constant_count: todo!("derive property at Kotlin line 33") }
    }

    pub fn decode_compound(&self, value: CompoundConstant) -> Literal {
        let constant_ref = self.encoder.find_ref(value);
        let compound_idx = constant_ref - self.simple_constant_count;
        return self.decoder.decode_compound_constant(compound_idx);
    }
}
