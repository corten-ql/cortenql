// Draft only. Source core/tenant/shared/src/test/kotlin/viaduct/tenant/runtime/jvm/InputDataValidatorTest.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 17
pub struct InputDataValidatorTest {
    schema: Inferred,
    parent: Inferred,
    adapter: Inferred,
}

impl InputDataValidatorTest {
    pub fn new() -> Self {
        Self { schema: UnExecutableSchemaGenerator::make_un_executable_schema(SchemaParser::new()::parse(todo!("translate StringTemplateExpression at Kotlin line 20").trim_indent())), parent: todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 38"), adapter: InputDataValidator::todo!("translate CallExpression at Kotlin line 39") }
    }

    pub fn literal_and_programmatic_defaults_permit_omission_but_never_explicit_null(&self) {
        let type_ = GraphQLInputObjectType::new_input_object()::name("Defaults".to_owned())::field(GraphQLInputObjectField::new_input_object_field()::name("literal".to_owned())::type_(GraphQLNonNull::non_null(Scalars::graph_ql_int))::default_value_literal(IntValue::new_int_value(5.to_big_integer())::build()))::field(GraphQLInputObjectField::new_input_object_field()::name("programmatic".to_owned())::type_(GraphQLNonNull::non_null(Scalars::graph_ql_int))::default_value_programmatic(7))::build();
        assert!(InputDataValidator::validate_and_copy(type_, HashMap::new(), self.adapter)::is_empty());
        todo!("translate ForExpression at Kotlin line 61");
    }

    pub fn nested_validation_preserves_raw_presence_and_detaches_collections(&self) {
        let child = mutable_map_of(todo!("translate BinaryExpression at Kotlin line 71"));
        let row = vec![1];
        let children = vec![child];
        let data = map_of(todo!("translate BinaryExpression at Kotlin line 75"), todo!("translate BinaryExpression at Kotlin line 76"), todo!("translate BinaryExpression at Kotlin line 77"), todo!("translate BinaryExpression at Kotlin line 78"));
        let copy = InputDataValidator::validate_and_copy(self.parent, data, self.adapter);
        child["required".to_owned()] = None;
        row[0] = None;
        children.clear();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 86")), copy["child".to_owned()]);
        assert_eq!(vec![map_of(todo!("translate BinaryExpression at Kotlin line 87"))], copy["children".to_owned()]);
        assert_eq!(vec![vec![1]], copy["matrix".to_owned()]);
        assert_eq!(vec![None, vec![None, 2]], copy["loose".to_owned()]);
        assert_false((todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 90")).contains_key("defaulted".to_owned()));
        todo!("translate CallExpression at Kotlin line 91");
    }

    pub fn validation_leaves_scalar_and_enum_representations_for_the_existing_normalizer(&self) {
        let json = map_of(todo!("translate BinaryExpression at Kotlin line 96"));
        let copy = InputDataValidator::validate_and_copy(self.parent, map_of(todo!("translate BinaryExpression at Kotlin line 100"), todo!("translate BinaryExpression at Kotlin line 100"), todo!("translate BinaryExpression at Kotlin line 100")), self.adapter);
        assert_same(Color::red, copy["color".to_owned()]);
        assert_same(json, copy["json".to_owned()]);
    }

    pub fn nested_omissions_and_nullability_failures_identify_the_full_field_path(&self) {
        let invalid_values = vec![todo!("translate BinaryExpression at Kotlin line 111"), todo!("translate BinaryExpression at Kotlin line 112"), todo!("translate BinaryExpression at Kotlin line 113"), todo!("translate BinaryExpression at Kotlin line 114"), todo!("translate BinaryExpression at Kotlin line 115"), todo!("translate BinaryExpression at Kotlin line 116"), todo!("translate BinaryExpression at Kotlin line 117")];
        todo!("translate ForExpression at Kotlin line 119");
        todo!("translate CallExpression at Kotlin line 125");
        todo!("translate CallExpression at Kotlin line 126");
    }

    pub fn nested_one_of_counts_supplied_fields_including_explicit_null(&self) {
        let invalid_choices = vec![HashMap::new(), map_of(todo!("translate BinaryExpression at Kotlin line 133")), map_of(todo!("translate BinaryExpression at Kotlin line 134"), todo!("translate BinaryExpression at Kotlin line 134"))];
        todo!("translate ForExpression at Kotlin line 136");
        let copy = InputDataValidator::validate_and_copy(self.parent, map_of(todo!("translate BinaryExpression at Kotlin line 144"), todo!("translate BinaryExpression at Kotlin line 144")), self.adapter);
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 147")), copy["choice".to_owned()]);
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct InputDataValidatorTest_InputWrapper {
    pub data: HashMap<String, Option<KotlinAny>>,
}

impl InputDataValidatorTest_InputWrapper {
    pub fn new(data: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { data }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InputDataValidatorTest_Color {
    RED
}
