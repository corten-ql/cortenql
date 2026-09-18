// Draft only. Source core/shared/mapping/src/test/kotlin/viaduct/mapping/graphql/GJValueConvTest.kt
use std::collections::{HashMap, HashSet};
use vd_shared_arbitrary::tests::kotest_property_base::KotestPropertyBase;
use vd_engine_api::tests::mocks::MockSchema;

// Kotlin line 37
pub struct GJValueConvTest {
    schema: Inferred,
}

impl GJValueConvTest {
    pub fn new() -> Self {
        Self { schema: MockSchema::mk(todo!("translate StringTemplateExpression at Kotlin line 39").trim_indent()) }
    }

    fn types(&self, include_scalars: bool, include_backing_data: bool, include_input_objects: bool, include_enums: bool, include_non_nulls: bool, include_lists: bool) -> Vec<GraphQLType> { self.schema.schema.all_types_as_list.todo!("translate CallExpression at Kotlin line 71").todo!("translate CallExpression at Kotlin line 81") }

    pub fn arbitrary_ir_values_can_be_roundtripped_through_gj_value(&self) { todo!("translate CallExpression at Kotlin line 101") }

    pub fn non_null_throws_when_null(&self) {
        let conv = GJValueConv::new(GraphQLNonNull::new(Scalars::graph_ql_int));
        todo!("translate CallExpression at Kotlin line 118");
        todo!("translate CallExpression at Kotlin line 119");
    }

    pub fn object_ignores_unknown_gj_fields(&self) {
        let conv = GJValueConv::new(self.schema.schema.get_type_as("SimpleInput".to_owned()));
        let ir = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 126");
        assert_false(ir.fields.contains("unknown".to_owned()));
    }

    pub fn object_throws_on_unknown_ir_fields(&self) {
        let conv = GJValueConv::new(self.schema.schema.get_type_as("SimpleInput".to_owned()));
        todo!("translate CallExpression at Kotlin line 140");
    }

    pub fn int_ish_values_can_be_roundtripped_with_range_check(&self) {
        check_range("Byte".to_owned(), todo!("translate BinaryExpression at Kotlin line 149"));
        check_range("Short".to_owned(), todo!("translate BinaryExpression at Kotlin line 150"));
        check_range("Int".to_owned(), todo!("translate BinaryExpression at Kotlin line 151"));
        check_range("Long".to_owned(), todo!("translate BinaryExpression at Kotlin line 152"));
    }

    pub fn big_decimal_values_retain_arbitrary_precision(&self) {
        let value = BigDecimal::new("12345678901234567890.12345678901234567890".to_owned());
        let conv = GJValueConv::new(todo!("translate PostfixExpression at Kotlin line 158"));
        vec![FloatValue::new(value), StringValue::new(value.to_string())].todo!("translate CallExpression at Kotlin line 163");
        assert_eq!(BigDecimal::new("12345678901234567890".to_owned()), (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 168")).value);
        assert_eq!(value, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 170")).value);
    }

    pub fn big_integer_values_retain_arbitrary_precision(&self) {
        let value = BigInteger::new("123456789012345678901234567890".to_owned());
        let conv = GJValueConv::new(todo!("translate PostfixExpression at Kotlin line 176"));
        vec![IntValue::new(value), FloatValue::new(value.to_big_decimal().set_scale(1)), StringValue::new(format!("{}.0", value))].todo!("translate CallExpression at Kotlin line 182");
        assert_eq!(value, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 185")).value);
        todo!("translate CallExpression at Kotlin line 186");
    }

    pub fn uncoerced_floats_can_be_roundtripped(&self) { todo!("translate CallExpression at Kotlin line 193") }

    pub fn uncoerced_lists_can_be_roundtripped(&self) { todo!("translate CallExpression at Kotlin line 204") }

    fn check_range(&self, type_name: String, range: (Number, Number)) {
        let conv = GJValueConv::new(todo!("translate PostfixExpression at Kotlin line 217"));
        check_ranges(conv, range);
    }

    fn check_ranges(&self, conv: Conv<Value<KotlinAny>, Value>, range: (Number, Number)) { todo!("translate CallExpression at Kotlin line 225") }

    fn contains(&self, value: BigInteger) -> bool { first.to_long().to_big_integer() <= value && second.to_long().to_big_integer() >= value }
}
