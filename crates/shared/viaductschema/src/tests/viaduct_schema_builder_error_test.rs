// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/builder/ViaductSchemaBuilderErrorTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 9
pub struct ViaductSchemaBuilderErrorTest {

}

impl ViaductSchemaBuilderErrorTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn schema_builder_cannot_be_reused_after_build(&self) {
        let builder = builder(ScalarTypeBuilder::new("Scalar".to_owned()));
        builder.build();
        let build_error = todo!("translate CallExpression at Kotlin line 15");
        assert_eq!("This ViaductSchemaBuilder has already been built".to_owned(), build_error.message);
        let add_error = todo!("translate CallExpression at Kotlin line 18");
        assert_eq!("This ViaductSchemaBuilder has already been built".to_owned(), add_error.message);
    }

    pub fn duplicate_top_level_definitions_use_the_last_definition(&self) {
        let schema = builder(ScalarTypeBuilder::new("Scalar".to_owned()), ScalarTypeBuilder::new("Scalar".to_owned())::description("last".to_owned()), DirectiveBuilder::new("directive".to_owned())::add_location(ViaductSchema::directive::location::object), DirectiveBuilder::new("directive".to_owned())::description("last".to_owned())::add_location(ViaductSchema::directive::location::object)).build();
        assert_eq!("last".to_owned(), schema.types.get_value("Scalar".to_owned()).description);
        assert_eq!("last".to_owned(), schema.directives.get_value("directive".to_owned()).description);
    }

    pub fn duplicate_directive_definition_arguments_use_the_last_argument(&self) {
        let schema = builder(ScalarTypeBuilder::new("String".to_owned()), DirectiveBuilder::new("directive".to_owned())::add_argument(ArgumentBuilder::new("argument".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_argument(ArgumentBuilder::new("argument".to_owned(), TypeExprBuilder::new("String".to_owned()))::description("last".to_owned()))::add_location(ViaductSchema::directive::location::object)).build();
        assert_eq!("last".to_owned(), schema.directives.get_value("directive".to_owned()).args.single().description);
    }

    pub fn duplicate_applied_directive_arguments_use_the_last_argument(&self) {
        let applied = AppliedDirectiveBuilder::new("directive".to_owned())::add_argument("argument".to_owned(), ViaductSchema::string_literal::of("first".to_owned()))::add_argument("argument".to_owned(), ViaductSchema::string_literal::of("second".to_owned()));
        let schema = builder(ScalarTypeBuilder::new("String".to_owned()), DirectiveBuilder::new("directive".to_owned())::add_argument(ArgumentBuilder::new("argument".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_location(ViaductSchema::directive::location::object), ScalarTypeBuilder::new("Scalar".to_owned())::add_applied_directive(applied)).build();
        assert_eq!(ViaductSchema::string_literal::of("second".to_owned()), schema.types.get_value("Scalar".to_owned()).applied_directives.single().arguments.get_value("argument".to_owned()));
    }

    pub fn contained_builders_cannot_be_attached_twice(&self) {
        let argument = ArgumentBuilder::new("argument".to_owned(), TypeExprBuilder::new("String".to_owned()));
        OutputFieldBuilder::new("first".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_argument(argument);
        let argument_error = todo!("translate CallExpression at Kotlin line 82");
        assert_eq!("ArgumentBuilder('argument') has already been added to OutputFieldBuilder('first')".to_owned(), argument_error.message);
        let output_field = OutputFieldBuilder::new("field".to_owned(), TypeExprBuilder::new("String".to_owned()));
        ObjectTypeBuilder::new("First".to_owned())::add_field(output_field);
        let output_field_error = todo!("translate CallExpression at Kotlin line 92");
        assert_eq!("OutputFieldBuilder('field') has already been added to ObjectTypeBuilder('First')".to_owned(), output_field_error.message);
        let input_field = InputFieldBuilder::new("field".to_owned(), TypeExprBuilder::new("String".to_owned()));
        InputObjectTypeBuilder::new("First".to_owned())::add_field(input_field);
        let input_field_error = todo!("translate CallExpression at Kotlin line 102");
        assert_eq!("InputFieldBuilder('field') has already been added to InputObjectTypeBuilder('First')".to_owned(), input_field_error.message);
    }

    pub fn type_expressions_must_refer_to_defined_types(&self) {
        assert_all(todo!("translate LambdaExpression at Kotlin line 114"), todo!("translate LambdaExpression at Kotlin line 123"), todo!("translate LambdaExpression at Kotlin line 132"), todo!("translate LambdaExpression at Kotlin line 144"), todo!("translate LambdaExpression at Kotlin line 153"));
    }

    pub fn operation_roots_must_refer_to_defined_object_types(&self) {
        assert_all(todo!("translate LambdaExpression at Kotlin line 169"), todo!("translate LambdaExpression at Kotlin line 178"), todo!("translate LambdaExpression at Kotlin line 188"), todo!("translate LambdaExpression at Kotlin line 198"));
    }

    pub fn extensions_must_refer_to_base_definitions_of_the_same_kind(&self) {
        assert_all(todo!("translate LambdaExpression at Kotlin line 214"), todo!("translate LambdaExpression at Kotlin line 217"), todo!("translate LambdaExpression at Kotlin line 220"), todo!("translate LambdaExpression at Kotlin line 223"), todo!("translate LambdaExpression at Kotlin line 226"), todo!("translate LambdaExpression at Kotlin line 229"), todo!("translate LambdaExpression at Kotlin line 232"));
    }

    pub fn union_members_must_refer_to_object_types(&self) {
        assert_all(todo!("translate LambdaExpression at Kotlin line 247"), todo!("translate LambdaExpression at Kotlin line 253"), todo!("translate LambdaExpression at Kotlin line 262"));
    }

    pub fn implemented_types_must_refer_to_interfaces(&self) {
        assert_all(todo!("translate LambdaExpression at Kotlin line 277"), todo!("translate LambdaExpression at Kotlin line 283"), todo!("translate LambdaExpression at Kotlin line 289"), todo!("translate LambdaExpression at Kotlin line 298"), todo!("translate LambdaExpression at Kotlin line 307"));
    }

    pub fn applied_directives_and_their_arguments_must_refer_to_definitions(&self) {
        assert_all(todo!("translate LambdaExpression at Kotlin line 322"), todo!("translate LambdaExpression at Kotlin line 331"));
    }

    fn assert_missing_extension_base(&self, extension: DefinitionBuilder) {
        assert_build_error("Type extension 'Missing' has no base definition".to_owned(), builder(extension));
    }

    fn builder(&self, definitions: DefinitionBuilder) -> ViaductSchemaBuilder { definitions.todo!("translate CallExpression at Kotlin line 355") }

    fn assert_build_error(&self, expected_message: String, builder: ViaductSchemaBuilder) {
        let error = todo!("translate CallExpression at Kotlin line 368");
        assert_eq!(expected_message, error.message);
    }
}
