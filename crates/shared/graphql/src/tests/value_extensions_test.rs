// Draft only. Source core/shared/graphql/src/test/kotlin/viaduct/graphql/utils/ValueExtensionsTest.kt
use std::collections::{HashMap, HashSet};
use crate::tests::utils_9436fccd::to_schema;

// Kotlin line 42
pub struct ValueExtensionsTest {

}

impl ValueExtensionsTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn raw_value_string_value(&self) {
        assert_eq!("string_value".to_owned(), StringValue::new_string_value("string_value".to_owned())::build()::raw_value());
    }

    pub fn raw_value_int_value(&self) {
        assert_eq!(1234, IntValue::new_int_value(BigInteger::value_of(1234))::build()::raw_value());
    }

    pub fn raw_value_boolean_value(&self) {
        assert!(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 55"));
    }

    pub fn raw_value_float_value(&self) {
        assert_eq!(1.34f, FloatValue::new_float_value(BigDecimal::value_of(1.34))::build()::raw_value());
    }

    pub fn raw_value_null_value(&self) {
        assert_null(NullValue::new_null_value()::build()::raw_value());
    }

    pub fn raw_value_array_value(&self) {
        assert_eq!(vec![1.34f, 1234, "string_value".to_owned()], ArrayValue::new_array_value()::values(vec![FloatValue::new_float_value(BigDecimal::value_of(1.34))::build(), IntValue::new_int_value(BigInteger::value_of(1234))::build(), StringValue::new_string_value("string_value".to_owned())::build()])::build()::raw_value());
    }

    pub fn raw_value_object_value(&self) {
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 87"));
        let obj_val = ObjectValue::new_object_value()::object_fields(vec![ObjectField::new_object_field()::name("floatVal".to_owned())::value(FloatValue::new_float_value(BigDecimal::value_of(1.34))::build())::build(), ObjectField::new_object_field()::name("intVal".to_owned())::value(IntValue::new_int_value(BigInteger::value_of(1234))::build())::build(), ObjectField::new_object_field()::name("stringVal".to_owned())::value(StringValue::new_string_value("string_value".to_owned())::build())::build(), ObjectField::new_object_field()::name("refVal".to_owned())::value(VariableReference::new_variable_reference()::name("var1".to_owned())::build())::build()])::build();
        assert_eq!(map_of(todo!("translate BinaryExpression at Kotlin line 118"), todo!("translate BinaryExpression at Kotlin line 118"), todo!("translate BinaryExpression at Kotlin line 118"), todo!("translate BinaryExpression at Kotlin line 118")), obj_val.raw_value(variables));
    }

    pub fn raw_value_enu_m_value(&self) {
        assert_eq!("enum_value".to_owned(), EnumValue::new_enum_value("enum_value".to_owned())::build()::raw_value());
    }

    pub fn raw_value_variable_reference(&self) {
        let variables = map_of(todo!("translate BinaryExpression at Kotlin line 130"));
        assert_eq!(42, VariableReference::new_variable_reference()::name("var1".to_owned())::build()::raw_value(variables));
    }

    pub fn raw_value_unknown_value(&self) {
        todo!("translate CallExpression at Kotlin line 143");
    }

    pub fn collect_variable_references_non_variable_value(&self) {
        assert_eq!(HashSet::new(), BooleanValue::of(true)::collect_variable_references());
    }

    pub fn collect_variable_references_variable_reference(&self) {
        assert_eq!(set_of("foo".to_owned()), VariableReference::of("foo".to_owned())::collect_variable_references());
    }

    pub fn collect_variable_references_variable_definition(&self) {
        assert_eq!(HashSet::new(), VariableDefinition::new("foo".to_owned(), TypeName::new("Int".to_owned()))::collect_variable_references());
    }

    pub fn collect_variable_references_following_fragments_only_this_node_and_the_fragments_it_spreads(&self) {
        let document = Parser::parse(todo!("translate StringTemplateExpression at Kotlin line 166").trim_indent());
        let fragments = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 172").java).todo!("translate CallExpression at Kotlin line 172");
        let b = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 173").java).single().selection_set.get_selections_of_type(todo!("translate ClassLiteralExpression at Kotlin line 174").java).todo!("translate CallExpression at Kotlin line 174");
        assert_eq!(set_of("inside".to_owned(), "spread".to_owned()), b.collect_variable_references_following_fragments(fragments));
    }

    pub fn collect_variable_references_document(&self) {
        todo!("translate NamedFunction at Kotlin line 181");
        "{__typename}".to_owned().assert_references();
        todo!("translate StringTemplateExpression at Kotlin line 189").assert_references();
        format!("{x(foo:\{})}", foo).assert_references("foo".to_owned());
        format!("{x(foo: \{}), y(bar: \{})}", foo, bar).assert_references("foo".to_owned(), "bar".to_owned());
        format!("{x @skip(if:\{})}", foo).assert_references("foo".to_owned());
        format!("{x(arg:{a:{b:{c:\{}}}})}", foo).assert_references("foo".to_owned());
        format!("{x(arg:[[[\{}]]])}", foo).assert_references("foo".to_owned());
    }

    pub fn collect_all_variable_usages_basic_field_argument(&self) {
        let schema = to_schema("type Query { field(arg: String!): String }".to_owned());
        let mut document = Parser::parse(format!("{ field(arg: \{}) }", var));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(1, all_usages.len());
        assert!(all_usages.contains_key("var".to_owned()));
        let mut usages = todo!("translate PostfixExpression at Kotlin line 217");
        assert_eq!(1, usages.len());
        let usage = usages.first();
        assert_eq!("field 'field', argument 'arg'".to_owned(), usage.context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(usage.type_));
        assert_eq!(false, usage.has_default_value);
    }

    pub fn collect_all_variable_usages_field_argument_with_default_value(&self) {
        let schema = to_schema("type Query { field(arg: String = \"default\"): String }".to_owned());
        let mut document = Parser::parse(format!("{ field(arg: \{}) }", var));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(1, all_usages.len());
        let mut usages = todo!("translate PostfixExpression at Kotlin line 233");
        assert_eq!(1, usages.len());
        let usage = usages.first();
        assert_eq!("field 'field', argument 'arg'".to_owned(), usage.context_string);
        assert_eq!("String".to_owned(), GraphQLTypeUtil::simple_print(usage.type_));
        assert_eq!(true, usage.has_default_value);
    }

    pub fn collect_all_variable_usages_field_argument_with_default_value_but_variable_in_array(&self) {
        let schema = to_schema("type Query { field(arg: [String!]! = [\"default1\", \"default2\"]): String }".to_owned());
        let document = Parser::parse(format!("{ field(arg: [\{}, \{}]) }", var1, var2));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(2, all_usages.len());
        assert!(all_usages.contains_key("var1".to_owned()));
        assert!(all_usages.contains_key("var2".to_owned()));
        all_usages.todo!("translate CallExpression at Kotlin line 254");
    }

    pub fn collect_all_variable_usages_directive_argument(&self) {
        let schema = to_schema("type Query { field: String }".to_owned());
        let mut document = Parser::parse(format!("{ field @skip(if: \{}) }", var));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(1, all_usages.len());
        let mut usages = todo!("translate PostfixExpression at Kotlin line 275");
        assert_eq!(1, usages.len());
        let usage = usages.first();
        assert_eq!("directive 'skip', argument 'if'".to_owned(), usage.context_string);
        assert_eq!("Boolean!".to_owned(), GraphQLTypeUtil::simple_print(usage.type_));
        assert_eq!(false, usage.has_default_value);
    }

    pub fn collect_all_variable_usages_input_object_field(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 286").trim_indent());
        let document = Parser::parse(format!("{ createUser(input: { name: \{}, age: \{} }) }", user_name, user_age));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(2, all_usages.len());
        assert!(all_usages.contains_key("userName".to_owned()));
        assert!(all_usages.contains_key("userAge".to_owned()));
        let user_name_usages = todo!("translate PostfixExpression at Kotlin line 299");
        assert_eq!(1, user_name_usages.len());
        let name_usage = user_name_usages.first();
        assert_eq!("input field 'UserInput.name'".to_owned(), name_usage.context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(name_usage.type_));
        let user_age_usages = todo!("translate PostfixExpression at Kotlin line 305");
        assert_eq!(1, user_age_usages.len());
        let age_usage = user_age_usages.first();
        assert_eq!("input field 'UserInput.age'".to_owned(), age_usage.context_string);
        assert_eq!("Int".to_owned(), GraphQLTypeUtil::simple_print(age_usage.type_));
    }

    pub fn collect_all_variable_usages_one_of_input_object_field(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 315").trim_indent());
        let mut document = Parser::parse(format!("{ process(input: { stringOption: \{} }) }", var));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(1, all_usages.len());
        let mut usages = todo!("translate PostfixExpression at Kotlin line 325");
        assert_eq!(1, usages.len());
        let usage = usages.first();
        assert_eq!("input field 'OneOfInput.stringOption'".to_owned(), usage.context_string);
        assert_eq!("String".to_owned(), GraphQLTypeUtil::simple_print(usage.type_));
    }

    pub fn collect_all_variable_usages_nested_input_object_fields(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 335").trim_indent());
        let mut document = Parser::parse(format!("{ process(input: { nested: { value: \{} } }) }", var));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(1, all_usages.len());
        let mut usages = todo!("translate PostfixExpression at Kotlin line 346");
        assert_eq!(1, usages.len());
        let usage = usages.first();
        assert_eq!("input field 'NestedInput.value'".to_owned(), usage.context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(usage.type_));
    }

    pub fn collect_all_variable_usages_mutation_field(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 356").trim_indent());
        let document = Parser::parse(format!("mutation { createUser(name: \{}, email: \{}) }", user_name, user_email));
        let all_usages = document.collect_all_variable_usages(schema, "Mutation".to_owned());
        assert_eq!(2, all_usages.len());
        assert!(all_usages.contains_key("userName".to_owned()));
        assert!(all_usages.contains_key("userEmail".to_owned()));
        let user_name_usages = todo!("translate PostfixExpression at Kotlin line 369");
        assert_eq!(1, user_name_usages.len());
        let user_name_usage = user_name_usages.first();
        assert_eq!("field 'createUser', argument 'name'".to_owned(), user_name_usage.context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(user_name_usage.type_));
        let user_email_usages = todo!("translate PostfixExpression at Kotlin line 375");
        assert_eq!(1, user_email_usages.len());
        let user_email_usage = user_email_usages.first();
        assert_eq!("field 'createUser', argument 'email'".to_owned(), user_email_usage.context_string);
        assert_eq!("String".to_owned(), GraphQLTypeUtil::simple_print(user_email_usage.type_));
    }

    pub fn collect_all_variable_usages_no_variable_usages(&self) {
        let schema = to_schema("type Query { field(arg: String!): String }".to_owned());
        let document = Parser::parse("{ field(arg: \"literal\") }".to_owned());
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(0, all_usages.len());
    }

    pub fn collect_all_variable_usages_multiple_usages_of_same_variable(&self) {
        let schema = to_schema("type Query { field1(arg: String!): String, field2(arg: String!): String }".to_owned());
        let mut document = Parser::parse(format!("{ field1(arg: \{}), field2(arg: \{}) }", var, var));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(1, all_usages.len());
        let mut usages = todo!("translate PostfixExpression at Kotlin line 400");
        assert_eq!(2, usages.len());
    }

    pub fn collect_all_variable_usages_fragment_not_on_root_type(&self) {
        let schema = to_schema("type Query { foo: Foo }, type Foo { field1(arg: String!): String }".to_owned());
        let mut document = Parser::parse(format!("fragment _ on Foo { field1(arg: \{}) }", var));
        let all_usages = document.collect_all_variable_usages(schema, "Foo".to_owned());
        assert_eq!(1, all_usages.len());
        let mut usages = todo!("translate PostfixExpression at Kotlin line 412");
        assert_eq!(1, usages.len());
        let usage = usages.first();
        assert_eq!("field 'field1', argument 'arg'".to_owned(), usage.context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(usage.type_));
    }

    pub fn collect_all_variable_usages_node_is_selection_set(&self) {
        let schema = to_schema("type Query { foo: Foo }, type Foo { field1(arg: String!): String }".to_owned());
        let mut document = Parser::parse(format!("fragment _ on Foo { field1(arg: \{}) }", var));
        let selection_set = document.get_first_definition_of_type(todo!("translate ClassLiteralExpression at Kotlin line 424").java).or_else_throw().selection_set;
        let all_usages = selection_set.collect_all_variable_usages(schema, "Foo".to_owned());
        assert_eq!(1, all_usages.len());
        let mut usages = todo!("translate PostfixExpression at Kotlin line 428");
        assert_eq!(1, usages.len());
        let usage = usages.first();
        assert_eq!("field 'field1', argument 'arg'".to_owned(), usage.context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(usage.type_));
    }

    pub fn collect_all_variable_usages_nested_fields_with_arguments_at_multiple_levels(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 438").trim_indent());
        let document = Parser::parse(format!("{ user(id: \{}) { posts(limit: \{}) { id } } }", user_id, post_limit));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(2, all_usages.len());
        assert!(all_usages.contains_key("userId".to_owned()));
        assert!(all_usages.contains_key("postLimit".to_owned()));
        let user_id_usages = todo!("translate PostfixExpression at Kotlin line 452");
        assert_eq!(1, user_id_usages.len());
        let user_id_usage = user_id_usages.first();
        assert_eq!("field 'user', argument 'id'".to_owned(), user_id_usage.context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(user_id_usage.type_));
        let post_limit_usages = todo!("translate PostfixExpression at Kotlin line 458");
        assert_eq!(1, post_limit_usages.len());
        let post_limit_usage = post_limit_usages.first();
        assert_eq!("field 'posts', argument 'limit'".to_owned(), post_limit_usage.context_string);
        assert_eq!("Int".to_owned(), GraphQLTypeUtil::simple_print(post_limit_usage.type_));
    }

    pub fn collect_all_variable_usages_mixed_directives_and_field_arguments(&self) {
        let schema = to_schema("type Query { field(arg: String!): String }".to_owned());
        let document = Parser::parse(format!("{ field(arg: \{}) @skip(if: \{}) }", field_var, skip_var));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(2, all_usages.len());
        assert!(all_usages.contains_key("fieldVar".to_owned()));
        assert!(all_usages.contains_key("skipVar".to_owned()));
        let field_var_usages = todo!("translate PostfixExpression at Kotlin line 476");
        assert_eq!(1, field_var_usages.len());
        let field_var_usage = field_var_usages.first();
        assert_eq!("field 'field', argument 'arg'".to_owned(), field_var_usage.context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(field_var_usage.type_));
        let skip_var_usages = todo!("translate PostfixExpression at Kotlin line 482");
        assert_eq!(1, skip_var_usages.len());
        let skip_var_usage = skip_var_usages.first();
        assert_eq!("directive 'skip', argument 'if'".to_owned(), skip_var_usage.context_string);
        assert_eq!("Boolean!".to_owned(), GraphQLTypeUtil::simple_print(skip_var_usage.type_));
    }

    pub fn collect_all_variable_usages_union_type_with_inline_fragments(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 492").trim_indent());
        let document = Parser::parse(todo!("translate StringTemplateExpression at Kotlin line 500").trim_indent());
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(3, all_usages.len());
        assert!(all_usages.contains_key("searchQuery".to_owned()));
        assert!(all_usages.contains_key("nameFilter".to_owned()));
        assert!(all_usages.contains_key("titleFilter".to_owned()));
        let search_query_usages = todo!("translate PostfixExpression at Kotlin line 521");
        assert_eq!(1, search_query_usages.len());
        let search_query_usage = search_query_usages.first();
        assert_eq!("field 'search', argument 'query'".to_owned(), search_query_usage.context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(search_query_usage.type_));
        let name_filter_usages = todo!("translate PostfixExpression at Kotlin line 527");
        assert_eq!(1, name_filter_usages.len());
        let name_filter_usage = name_filter_usages.first();
        assert_eq!("field 'name', argument 'filter'".to_owned(), name_filter_usage.context_string);
        assert_eq!("String".to_owned(), GraphQLTypeUtil::simple_print(name_filter_usage.type_));
        let title_filter_usages = todo!("translate PostfixExpression at Kotlin line 533");
        assert_eq!(1, title_filter_usages.len());
        let title_filter_usage = title_filter_usages.first();
        assert_eq!("field 'title', argument 'filter'".to_owned(), title_filter_usage.context_string);
        assert_eq!("String".to_owned(), GraphQLTypeUtil::simple_print(title_filter_usage.type_));
    }

    pub fn collect_all_variable_usages_directive_with_nested_array_argument_containing_variables(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 543").trim_indent());
        let document = Parser::parse(format!("{ field @matrix(values: [[\{}, 5], [\{}]]) }", var1, var3));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(2, all_usages.len());
        assert!(all_usages.contains_key("var1".to_owned()));
        assert!(all_usages.contains_key("var3".to_owned()));
        all_usages.todo!("translate CallExpression at Kotlin line 559");
    }

    pub fn collect_all_variable_usages_array_elements_do_not_inherit_parent_has_default_value(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 571").trim_indent());
        let document = Parser::parse(format!("{ field @filter(values: [\{}, \{}]) }", var1, var2));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(2, all_usages.len());
        assert!(all_usages.contains_key("var1".to_owned()));
        assert!(all_usages.contains_key("var2".to_owned()));
        all_usages.todo!("translate CallExpression at Kotlin line 586");
    }

    pub fn collect_all_variable_usages_directive_with_deeply_nested_array_of_input_object_type(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 602").trim_indent());
        let document = Parser::parse(todo!("translate StringTemplateExpression at Kotlin line 610").trim_indent());
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(3, all_usages.len());
        assert!(all_usages.contains_key("var1".to_owned()));
        assert!(all_usages.contains_key("var2".to_owned()));
        assert!(all_usages.contains_key("var3".to_owned()));
        let var1_usages = todo!("translate PostfixExpression at Kotlin line 628");
        assert_eq!(1, var1_usages.len());
        assert_eq!("directive 'complex', argument 'data'".to_owned(), var1_usages.first().context_string);
        assert_eq!("ContainerInput!".to_owned(), GraphQLTypeUtil::simple_print(var1_usages.first().type_));
        let var2_usages = todo!("translate PostfixExpression at Kotlin line 634");
        assert_eq!(1, var2_usages.len());
        assert_eq!("input field 'NestedInput.value'".to_owned(), var2_usages.first().context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(var2_usages.first().type_));
        let var3_usages = todo!("translate PostfixExpression at Kotlin line 639");
        assert_eq!(1, var3_usages.len());
        assert_eq!("input field 'NestedInput.value'".to_owned(), var3_usages.first().context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(var3_usages.first().type_));
    }

    pub fn collect_all_variable_usages_field_argument_with_deeply_nested_array_of_input_object_type(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 648").trim_indent());
        let document = Parser::parse(todo!("translate StringTemplateExpression at Kotlin line 655").trim_indent());
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned());
        assert_eq!(3, all_usages.len());
        assert!(all_usages.contains_key("var1".to_owned()));
        assert!(all_usages.contains_key("var2".to_owned()));
        assert!(all_usages.contains_key("var3".to_owned()));
        let var1_usages = todo!("translate PostfixExpression at Kotlin line 673");
        assert_eq!(1, var1_usages.len());
        assert_eq!("field 'field', argument 'data'".to_owned(), var1_usages.first().context_string);
        assert_eq!("ContainerInput!".to_owned(), GraphQLTypeUtil::simple_print(var1_usages.first().type_));
        let var2_usages = todo!("translate PostfixExpression at Kotlin line 679");
        assert_eq!(1, var2_usages.len());
        assert_eq!("input field 'NestedInput.value'".to_owned(), var2_usages.first().context_string);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(var2_usages.first().type_));
        let var3_usages = todo!("translate PostfixExpression at Kotlin line 684");
        assert_eq!(1, var3_usages.len());
        assert_eq!("input field 'NestedInput.value'".to_owned(), var3_usages.first().context_string);
        assert_eq!("[String!]!".to_owned(), GraphQLTypeUtil::simple_print(var3_usages.first().type_));
    }

    pub fn collect_all_variable_usages_collects_variables_from_fragment_spread(&self) {
        let schema = to_schema("type Query { foo: Foo } type Foo { bar(filter: String): String, baz: String }".to_owned());
        let document = Parser::parse(todo!("translate StringTemplateExpression at Kotlin line 694").trim_indent());
        let fragment_def = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 707").java).first();
        let fragment_map = map_of(todo!("translate BinaryExpression at Kotlin line 708"));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned(), fragment_map);
        assert_eq!(2, all_usages.len());
        assert!(all_usages.contains_key("filterValue".to_owned()));
        assert!(all_usages.contains_key("shouldInclude".to_owned()));
        let filter_usages = todo!("translate PostfixExpression at Kotlin line 716");
        assert_eq!(1, filter_usages.len());
        assert_eq!("field 'bar', argument 'filter'".to_owned(), filter_usages.first().context_string);
        assert_eq!("String".to_owned(), GraphQLTypeUtil::simple_print(filter_usages.first().type_));
        let include_usages = todo!("translate PostfixExpression at Kotlin line 721");
        assert_eq!(1, include_usages.len());
        assert_eq!("directive 'include', argument 'if'".to_owned(), include_usages.first().context_string);
        assert_eq!("Boolean!".to_owned(), GraphQLTypeUtil::simple_print(include_usages.first().type_));
    }

    pub fn collect_all_variable_usages_collects_variables_from_directive_on_fragment_spread(&self) {
        let schema = to_schema("type Query { foo: Foo } type Foo { bar: String }".to_owned());
        let document = Parser::parse(todo!("translate StringTemplateExpression at Kotlin line 731").trim_indent());
        let fragment_def = document.get_definitions_of_type(todo!("translate ClassLiteralExpression at Kotlin line 743").java).first();
        let fragment_map = map_of(todo!("translate BinaryExpression at Kotlin line 744"));
        let all_usages = document.collect_all_variable_usages(schema, "Query".to_owned(), fragment_map);
        assert_eq!(1, all_usages.len());
        assert!(all_usages.contains_key("shouldIncludeFragment".to_owned()));
        let usages = todo!("translate PostfixExpression at Kotlin line 751");
        assert_eq!(1, usages.len());
        assert_eq!("directive 'include', argument 'if'".to_owned(), usages.first().context_string);
        assert_eq!("Boolean!".to_owned(), GraphQLTypeUtil::simple_print(usages.first().type_));
    }

    pub fn collect_variable_usages_gets_all_usages_for_variable(&self) {
        let schema = to_schema("type Query { field1(arg: String!): String, field2(arg: Int!): String, field3(arg: String!): String }".to_owned());
        let document = Parser::parse(format!("{ field1(arg: \{}), field2(arg: \{}), field3(arg: \{}) }", var1, var2, var1));
        let var1_usages = document.collect_variable_usages(schema, "var1".to_owned(), "Query".to_owned());
        assert_eq!(2, var1_usages.len());
        let usage_contexts = var1_usages.todo!("translate CallExpression at Kotlin line 765").to_set();
        assert!(usage_contexts.contains("field 'field1', argument 'arg'".to_owned()));
        assert!(usage_contexts.contains("field 'field3', argument 'arg'".to_owned()));
        var1_usages.todo!("translate CallExpression at Kotlin line 768");
    }

    pub fn collect_variable_definitions_transforms_usages_to_definitions(&self) {
        let schema = to_schema(todo!("translate StringTemplateExpression at Kotlin line 776").trim_indent());
        let document = Parser::parse(format!("{ f1(a: \{}), f2(a: \{}), f3(a: \{}), f4(a: \{}) }", var1, var2, var1, var1));
        let definitions = document.collect_variable_definitions(schema, "Query".to_owned());
        assert_eq!(2, definitions.len());
        let var_names = definitions.todo!("translate CallExpression at Kotlin line 790").to_set();
        assert!(var_names.contains("var1".to_owned()));
        assert!(var_names.contains("var2".to_owned()));
        let var1_def = definitions.todo!("translate CallExpression at Kotlin line 794");
        assert_eq!("String!".to_owned(), AstPrinter::print_ast(var1_def.type_));
        let var2_def = definitions.todo!("translate CallExpression at Kotlin line 797");
        assert_eq!("[Int!]".to_owned(), AstPrinter::print_ast(var2_def.type_));
    }

    pub fn combine_nullability_requirements_simple_case(&self) {
        let result = combine_input_types(Scalars::graph_ql_string, GraphQLNonNull::non_null(Scalars::graph_ql_string));
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(result));
    }

    pub fn combine_nullability_requirements_list_with_nullable_vs_non_null_elements(&self) {
        let type1 = GraphQLList::list(Scalars::graph_ql_string);
        let type2 = GraphQLList::list(GraphQLNonNull::non_null(Scalars::graph_ql_string));
        let result = combine_input_types(type1, type2);
        assert_eq!("[String!]".to_owned(), GraphQLTypeUtil::simple_print(result));
    }

    pub fn combine_nullability_requirements_nullable_vs_non_null_list(&self) {
        let type1 = GraphQLList::list(Scalars::graph_ql_string);
        let type2 = GraphQLNonNull::non_null(GraphQLList::list(Scalars::graph_ql_string));
        let result = combine_input_types(type1, type2);
        assert_eq!("[String]!".to_owned(), GraphQLTypeUtil::simple_print(result));
    }

    pub fn combine_nullability_requirements_nested_lists(&self) {
        let type1 = GraphQLList::list(GraphQLNonNull::non_null(GraphQLList::list(Scalars::graph_ql_string)));
        let type2 = GraphQLNonNull::non_null(GraphQLList::list(GraphQLList::list(GraphQLNonNull::non_null(Scalars::graph_ql_string))));
        let result = combine_input_types(type1, type2);
        assert_eq!("[[String!]!]!".to_owned(), GraphQLTypeUtil::simple_print(result));
    }

    pub fn combine_nullability_requirements_list_with_nullable_scalar(&self) {
        let type1 = GraphQLList::list(GraphQLNonNull::non_null(Scalars::graph_ql_string));
        let type2 = Scalars::graph_ql_string;
        let result = combine_input_types(type1, type2);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(result));
    }

    pub fn combine_nullability_requirements_list_with_non_nullable_scalar(&self) {
        let type1 = GraphQLNonNull::non_null(Scalars::graph_ql_string);
        let type2 = GraphQLList::list(Scalars::graph_ql_string);
        let result = combine_input_types(type1, type2);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(result));
    }

    pub fn combine_nullability_requirements_nested_list_with_scalar(&self) {
        let type1 = GraphQLList::list(GraphQLList::list(Scalars::graph_ql_string));
        let type2 = GraphQLNonNull::non_null(Scalars::graph_ql_string);
        let result = combine_input_types(type1, type2);
        assert_eq!("String!".to_owned(), GraphQLTypeUtil::simple_print(result));
    }

    pub fn combine_nullability_requirements_fails_with_incompatible_types(&self) {
        let type1 = GraphQLList::list(GraphQLNonNull::non_null(Scalars::graph_ql_int));
        let type2 = Scalars::graph_ql_string;
        todo!("translate CallExpression at Kotlin line 859");
    }
}

pub struct ValueExtensionsTest_Companion {

}

impl ValueExtensionsTest_Companion {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct ValueExtensionsTest_Companion_UnknownValue {

}

impl ValueExtensionsTest_Companion_UnknownValue {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn get_source_location(&self) -> SourceLocation {
        TODO::new("Not yet implemented".to_owned());
    }

    pub fn get_children(&self) -> Vec<Node<Node<KotlinAny>>> {
        TODO::new("Not yet implemented".to_owned());
    }

    pub fn is_equal_to(&self, node: Option<Node<Node<KotlinAny>>>) -> bool {
        TODO::new("Not yet implemented".to_owned());
    }

    pub fn get_comments(&self) -> Vec<Comment> {
        TODO::new("Not yet implemented".to_owned());
    }

    pub fn get_additional_data(&self) -> HashMap<String, String> {
        TODO::new("Not yet implemented".to_owned());
    }

    pub fn get_ignored_chars(&self) -> IgnoredChars {
        TODO::new("Not yet implemented".to_owned());
    }

    pub fn get_named_children(&self) -> NodeChildrenContainer {
        TODO::new("Not yet implemented".to_owned());
    }

    pub fn deep_copy(&self) -> UnknownValue {
        TODO::new("Not yet implemented".to_owned());
    }

    pub fn accept(&self, context: TraverserContext<Node<Node<KotlinAny>>>, visitor: NodeVisitor) -> TraversalControl {
        TODO::new("Not yet implemented".to_owned());
    }

    pub fn with_new_children(&self, new_children: NodeChildrenContainer) -> UnknownValue {
        TODO::new("Not yet implemented".to_owned());
    }
}
