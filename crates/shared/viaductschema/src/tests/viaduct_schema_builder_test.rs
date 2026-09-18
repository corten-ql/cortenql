// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/builder/ViaductSchemaBuilderTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::utils::unparse_wrappers;
use vd_shared_utils::h_map::HMap;

// Kotlin line 14
pub struct ViaductSchemaBuilderTest {

}

impl ViaductSchemaBuilderTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn builds_definitions_extensions_and_derived_relationships(&self) {
        let private_key = HMap::key::of("private".to_owned());
        let id_type = TypeExprBuilder::new("String".to_owned(), false);
        let user_list_type = TypeExprBuilder::new("User".to_owned(), false)::list(false);
        let enum_extension = EnumTypeExtensionBuilder::new("Role".to_owned())::add_value(EnumValueBuilder::new("ADMIN".to_owned()));
        let input_extension = InputObjectTypeExtensionBuilder::new("Filter".to_owned())::add_field(InputFieldBuilder::new("exact".to_owned(), TypeExprBuilder::new("String".to_owned())));
        let interface_extension = InterfaceTypeExtensionBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("label".to_owned(), TypeExprBuilder::new("String".to_owned())));
        let object_extension = ObjectTypeExtensionBuilder::new("User".to_owned())::add_field(OutputFieldBuilder::new("label".to_owned(), TypeExprBuilder::new("String".to_owned())));
        let union_extension = UnionTypeExtensionBuilder::new("SearchResult".to_owned())::add_member("Query".to_owned());
        let scalar_extension = ScalarTypeExtensionBuilder::new("String".to_owned());
        let role = EnumTypeBuilder::new("Role".to_owned())::add_value(EnumValueBuilder::new("USER".to_owned())::put(private_key, "enum value".to_owned()));
        let filter = InputObjectTypeBuilder::new("Filter".to_owned())::add_field(InputFieldBuilder::new("term".to_owned(), TypeExprBuilder::new("String".to_owned())));
        let node = InterfaceTypeBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), id_type));
        let user = ObjectTypeBuilder::new("User".to_owned())::add_interface("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), id_type)::put(private_key, "field".to_owned()))::put(private_key, "type".to_owned());
        let query = ObjectTypeBuilder::new("Query".to_owned())::add_field(OutputFieldBuilder::new("users".to_owned(), user_list_type)::add_argument(ArgumentBuilder::new("filter".to_owned(), TypeExprBuilder::new("Filter".to_owned()))));
        let search_result = UnionTypeBuilder::new("SearchResult".to_owned())::add_member("User".to_owned());
        let schema = ViaductSchemaBuilder::new(true)::add_definition(enum_extension)::add_definition(input_extension)::add_definition(interface_extension)::add_definition(object_extension)::add_definition(union_extension)::add_definition(scalar_extension)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(role)::add_definition(filter)::add_definition(node)::add_definition(user)::add_definition(query)::add_definition(search_result)::build();
        assert_eq!("Query".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 79"));
        assert_eq!(vec!["USER".to_owned(), "ADMIN".to_owned()], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 80")).values.todo!("translate CallExpression at Kotlin line 80"));
        assert_eq!(vec!["term".to_owned(), "exact".to_owned()], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 81")).fields.todo!("translate CallExpression at Kotlin line 81"));
        assert_eq!(2, (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 82")).extensions.len());
        let node_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 84");
        let user_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 85");
        let search_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 86");
        assert_eq!(set_of(user_def), node_def.possible_object_types);
        assert_eq!(vec![search_def], user_def.unions);
        assert!(todo!("translate PostfixExpression at Kotlin line 89").is_override);
        assert_eq!("type".to_owned(), user_def.holder[private_key]);
        assert_eq!("field".to_owned(), todo!("translate PostfixExpression at Kotlin line 91").holder[private_key]);
        assert_eq!("enum value".to_owned(), todo!("translate PostfixExpression at Kotlin line 92").holder[private_key]);
        let users_type = todo!("translate PostfixExpression at Kotlin line 94").type_;
        assert_eq!("User".to_owned(), users_type.base_type_def.name);
        assert_eq!(1, users_type.list_depth);
        assert_false(users_type.nullable_at_depth(0));
        assert_false(users_type.nullable_at_depth(1));
    }

    pub fn never_has_args_includes_arguments_added_by_object_and_interface_implementations(&self) {
        let string_type = TypeExprBuilder::new("String".to_owned());
        let schema = ViaductSchemaBuilder::new(true)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(ObjectTypeBuilder::new("Query".to_owned())::add_interface("A".to_owned())::add_field(OutputFieldBuilder::new("objectArgs".to_owned(), string_type)::add_argument(ArgumentBuilder::new("arg".to_owned(), string_type)))::add_field(OutputFieldBuilder::new("interfaceArgs".to_owned(), string_type)))::add_definition(InterfaceTypeBuilder::new("B".to_owned())::add_interface("A".to_owned())::add_field(OutputFieldBuilder::new("objectArgs".to_owned(), string_type))::add_field(OutputFieldBuilder::new("interfaceArgs".to_owned(), string_type)::add_argument(ArgumentBuilder::new("arg".to_owned(), string_type))))::add_definition(InterfaceTypeBuilder::new("A".to_owned())::add_field(OutputFieldBuilder::new("objectArgs".to_owned(), string_type))::add_field(OutputFieldBuilder::new("interfaceArgs".to_owned(), string_type)))::build();
        let a = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 128");
        let b = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 129");
        assert_false(todo!("translate PostfixExpression at Kotlin line 130").never_has_args());
        assert_false(todo!("translate PostfixExpression at Kotlin line 131").never_has_args());
        assert!(todo!("translate PostfixExpression at Kotlin line 132").never_has_args());
        assert_false(todo!("translate PostfixExpression at Kotlin line 133").never_has_args());
        assert_false(todo!("translate PostfixExpression at Kotlin line 134").never_has_args());
        assert!(todo!("translate PostfixExpression at Kotlin line 135").never_has_args());
    }

    pub fn type_expression_list_wrappers_are_immutable_and_reusable(&self) {
        let base = TypeExprBuilder::new("String".to_owned(), false);
        let nullable_list = base.list();
        let nested = nullable_list.list(false);
        assert_eq!("String".to_owned(), nested.base_type_name);
        assert_false(nested.base_type_nullable);
        let query = ObjectTypeBuilder::new("Query".to_owned())::add_field(OutputFieldBuilder::new("base".to_owned(), base))::add_field(OutputFieldBuilder::new("list".to_owned(), nullable_list))::add_field(OutputFieldBuilder::new("nested".to_owned(), nested));
        let schema = ViaductSchemaBuilder::new(true)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(query)::build();
        assert_eq!("!".to_owned(), todo!("translate PostfixExpression at Kotlin line 158").type_.unparse_wrappers());
        assert_eq!("?!".to_owned(), todo!("translate PostfixExpression at Kotlin line 159").type_.unparse_wrappers());
        assert_eq!("!?!".to_owned(), todo!("translate PostfixExpression at Kotlin line 160").type_.unparse_wrappers());
    }

    pub fn resolves_self_recursive_and_mutually_recursive_references(&self) {
        let schema = ViaductSchemaBuilder::new(None, true)::add_definition(ObjectTypeBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("next".to_owned(), TypeExprBuilder::new("Node".to_owned()))))::add_definition(ObjectTypeBuilder::new("Left".to_owned())::add_field(OutputFieldBuilder::new("right".to_owned(), TypeExprBuilder::new("Right".to_owned()))))::add_definition(ObjectTypeBuilder::new("Right".to_owned())::add_field(OutputFieldBuilder::new("left".to_owned(), TypeExprBuilder::new("Left".to_owned()))))::build();
        assert_eq!("Node".to_owned(), todo!("translate PostfixExpression at Kotlin line 182").type_.base_type_def.name);
        assert_eq!("Right".to_owned(), todo!("translate PostfixExpression at Kotlin line 187").type_.base_type_def.name);
        assert_eq!("Left".to_owned(), todo!("translate PostfixExpression at Kotlin line 192").type_.base_type_def.name);
    }

    pub fn resolves_nonstandard_operation_roots(&self) {
        let schema = ViaductSchemaBuilder::new("Read".to_owned(), "Write".to_owned(), "Watch".to_owned(), true)::add_definition(ObjectTypeBuilder::new("Read".to_owned()))::add_definition(ObjectTypeBuilder::new("Write".to_owned()))::add_definition(ObjectTypeBuilder::new("Watch".to_owned()))::build();
        assert_eq!("Read".to_owned(), todo!("translate PostfixExpression at Kotlin line 210").name);
        assert_eq!("Write".to_owned(), todo!("translate PostfixExpression at Kotlin line 211").name);
        assert_eq!("Watch".to_owned(), todo!("translate PostfixExpression at Kotlin line 212").name);
    }

    pub fn resolves_interface_and_union_memberships_introduced_by_extensions(&self) {
        let schema = ViaductSchemaBuilder::new(None, true)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(InterfaceTypeBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), TypeExprBuilder::new("String".to_owned()))))::add_definition(ObjectTypeBuilder::new("User".to_owned()))::add_definition(ObjectTypeExtensionBuilder::new("User".to_owned())::add_interface("Node".to_owned()))::add_definition(UnionTypeBuilder::new("SearchResult".to_owned()))::add_definition(UnionTypeExtensionBuilder::new("SearchResult".to_owned())::add_member("User".to_owned()))::build();
        let user = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 236");
        let search_result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 237");
        assert_eq!(vec!["Node".to_owned()], user.supers.todo!("translate CallExpression at Kotlin line 238"));
        assert_eq!(vec!["User".to_owned()], search_result.extensions.todo!("translate CallExpression at Kotlin line 239").todo!("translate CallExpression at Kotlin line 239"));
    }

    pub fn derived_memberships_list_each_referencing_type_once_in_definition_order(&self) {
        let string_type = TypeExprBuilder::new("String".to_owned());
        let schema = ViaductSchemaBuilder::new(None, true)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(UnionTypeBuilder::new("Late".to_owned())::add_member("B".to_owned())::add_member("A".to_owned()))::add_definition(ObjectTypeBuilder::new("B".to_owned())::add_interface("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), string_type)))::add_definition(InterfaceTypeBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), string_type)))::add_definition(InterfaceTypeBuilder::new("Unimplemented".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), string_type)))::add_definition(ObjectTypeBuilder::new("A".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), string_type)))::add_definition(ObjectTypeExtensionBuilder::new("A".to_owned())::add_interface("Node".to_owned()))::add_definition(ObjectTypeBuilder::new("Alone".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), string_type)))::add_definition(UnionTypeBuilder::new("Early".to_owned())::add_member("A".to_owned()))::add_definition(UnionTypeExtensionBuilder::new("Early".to_owned())::add_member("A".to_owned())::add_member("B".to_owned()))::build();
        let a = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 261");
        let b = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 262");
        let alone = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 263");
        let node = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 264");
        let unimplemented = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 265");
        assert_eq!(vec!["Late".to_owned(), "Early".to_owned()], a.unions.todo!("translate CallExpression at Kotlin line 267"));
        assert_eq!(vec!["Late".to_owned(), "Early".to_owned()], b.unions.todo!("translate CallExpression at Kotlin line 268"));
        assert!(alone.unions.is_empty());
        assert_eq!(vec!["B".to_owned(), "A".to_owned()], node.possible_object_types.todo!("translate CallExpression at Kotlin line 270"));
        assert!(unimplemented.possible_object_types.is_empty());
    }

    pub fn duplicate_contained_additions_use_the_last_value(&self) {
        let schema = ViaductSchemaBuilder::new(None, true)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(InterfaceTypeBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), TypeExprBuilder::new("String".to_owned()))))::add_definition(ObjectTypeBuilder::new("User".to_owned())::add_interface("Node".to_owned())::add_interface("Node".to_owned())::add_field(OutputFieldBuilder::new("name".to_owned(), TypeExprBuilder::new("String".to_owned()))::description("first".to_owned())::add_argument(ArgumentBuilder::new("format".to_owned(), TypeExprBuilder::new("String".to_owned()))::description("first".to_owned())))::add_field(OutputFieldBuilder::new("name".to_owned(), TypeExprBuilder::new("String".to_owned()))::description("last".to_owned())::add_argument(ArgumentBuilder::new("format".to_owned(), TypeExprBuilder::new("String".to_owned()))::description("last".to_owned()))))::add_definition(ObjectTypeExtensionBuilder::new("User".to_owned())::add_field(OutputFieldBuilder::new("name".to_owned(), TypeExprBuilder::new("String".to_owned()))::description("extension-last".to_owned())::add_argument(ArgumentBuilder::new("format".to_owned(), TypeExprBuilder::new("String".to_owned()))::description("extension-last".to_owned()))))::add_definition(EnumTypeBuilder::new("Role".to_owned())::add_value(EnumValueBuilder::new("USER".to_owned())::description("first".to_owned()))::add_value(EnumValueBuilder::new("USER".to_owned())::description("last".to_owned())))::add_definition(UnionTypeBuilder::new("Result".to_owned())::add_member("User".to_owned())::add_member("User".to_owned()))::build();
        let user = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 323");
        assert_eq!(vec!["Node".to_owned()], user.supers.todo!("translate CallExpression at Kotlin line 324"));
        assert_eq!("extension-last".to_owned(), todo!("translate PostfixExpression at Kotlin line 325").description);
        assert_eq!("extension-last".to_owned(), todo!("translate PostfixExpression at Kotlin line 326").args.single().description);
        assert_eq!("last".to_owned(), todo!("translate PostfixExpression at Kotlin line 329").description);
        assert_eq!(vec!["User".to_owned()], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 333")).extensions.todo!("translate CallExpression at Kotlin line 334").todo!("translate CallExpression at Kotlin line 335"));
    }

    pub fn exposes_configured_operation_roots_and_standard_definition_policy(&self) {
        let builder = ViaductSchemaBuilder::new("Read".to_owned(), "Write".to_owned(), "Watch".to_owned(), true);
        assert_eq!("Read".to_owned(), builder.query_type_name);
        assert_eq!("Write".to_owned(), builder.mutation_type_name);
        assert_eq!("Watch".to_owned(), builder.subscription_type_name);
        assert!(builder.no_standard_defs);
    }

    pub fn applied_directive_arguments_are_made_dense(&self) {
        let directive = DirectiveBuilder::new("tag".to_owned())::add_argument(ArgumentBuilder::new("required".to_owned(), TypeExprBuilder::new("String".to_owned(), false)))::add_argument(ArgumentBuilder::new("nullable".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_argument(ArgumentBuilder::new("defaulted".to_owned(), TypeExprBuilder::new("String".to_owned(), false))::default_value(ViaductSchema::string_literal::of("default".to_owned())))::add_location(ViaductSchema::directive::location::field_definition);
        let applied = AppliedDirectiveBuilder::new("tag".to_owned())::add_argument("required".to_owned(), ViaductSchema::string_literal::of("provided".to_owned()));
        let query = ObjectTypeBuilder::new("Query".to_owned())::add_field(OutputFieldBuilder::new("value".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_applied_directive(applied));
        let schema = ViaductSchemaBuilder::new(true)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(directive)::add_definition(query)::build();
        let arguments = todo!("translate PostfixExpression at Kotlin line 382").applied_directives.single().arguments;
        assert_eq!(ViaductSchema::string_literal::of("provided".to_owned()), arguments["required".to_owned()]);
        assert_eq!(ViaductSchema::null, arguments["nullable".to_owned()]);
        assert_eq!(ViaductSchema::string_literal::of("default".to_owned()), arguments["defaulted".to_owned()]);
    }

    pub fn defaults_are_absent_until_explicitly_supplied(&self) {
        let query = ObjectTypeBuilder::new("Query".to_owned())::add_field(OutputFieldBuilder::new("value".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_argument(ArgumentBuilder::new("absent".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_argument(ArgumentBuilder::new("explicitNull".to_owned(), TypeExprBuilder::new("String".to_owned()))::default_value(ViaductSchema::null)));
        let input = InputObjectTypeBuilder::new("Input".to_owned())::add_field(InputFieldBuilder::new("absent".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_field(InputFieldBuilder::new("explicitNull".to_owned(), TypeExprBuilder::new("String".to_owned()))::default_value(ViaductSchema::null));
        let schema = ViaductSchemaBuilder::new(true)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(query)::add_definition(input)::build();
        let args = todo!("translate PostfixExpression at Kotlin line 414").args.todo!("translate CallExpression at Kotlin line 414");
        assert_false(args.get_value("absent".to_owned()).has_default);
        assert!(args.get_value("explicitNull".to_owned()).has_default);
        assert_same(ViaductSchema::null, args.get_value("explicitNull".to_owned()).default_value);
        let fields = (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 419")).fields.todo!("translate CallExpression at Kotlin line 419");
        assert_false(fields.get_value("absent".to_owned()).has_default);
        assert!(fields.get_value("explicitNull".to_owned()).has_default);
        assert_same(ViaductSchema::null, fields.get_value("explicitNull".to_owned()).default_value);
    }

    pub fn standard_definitions_are_included_unless_disabled(&self) {
        let standard = ViaductSchemaBuilder::new(None)::build();
        let minimal = ViaductSchemaBuilder::new(None, true)::build();
        assert_eq!(set_of("Int".to_owned(), "Float".to_owned(), "String".to_owned(), "Boolean".to_owned(), "ID".to_owned()), standard.types.keys);
        assert_eq!(set_of("defer".to_owned(), "deprecated".to_owned(), "include".to_owned(), "oneOf".to_owned(), "skip".to_owned(), "specifiedBy".to_owned()), standard.directives.keys);
        assert!(minimal.types.is_empty());
        assert!(minimal.directives.is_empty());
        assert_null(minimal.query_type_def);
    }

    pub fn mutable_builders_have_one_owner(&self) {
        let value = EnumValueBuilder::new("VALUE".to_owned());
        EnumTypeBuilder::new("First".to_owned())::add_value(value);
        todo!("translate CallExpression at Kotlin line 445");
        let definition = ScalarTypeBuilder::new("Scalar".to_owned());
        ViaductSchemaBuilder::new(None, true)::add_definition(definition);
        todo!("translate CallExpression at Kotlin line 451");
        let directive = AppliedDirectiveBuilder::new("tag".to_owned());
        OutputFieldBuilder::new("first".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_applied_directive(directive);
        todo!("translate CallExpression at Kotlin line 457");
    }

    pub fn missing_required_directive_argument_fails_build(&self) {
        let directive = DirectiveBuilder::new("tag".to_owned())::add_argument(ArgumentBuilder::new("required".to_owned(), TypeExprBuilder::new("String".to_owned(), false)))::add_location(ViaductSchema::directive::location::field_definition);
        let query = ObjectTypeBuilder::new("Query".to_owned())::add_field(OutputFieldBuilder::new("value".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_applied_directive(AppliedDirectiveBuilder::new("tag".to_owned())));
        let builder = ViaductSchemaBuilder::new(true)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(directive)::add_definition(query);
        let error = todo!("translate CallExpression at Kotlin line 480");
        assert_eq!("No value for required argument 'required' of directive @tag".to_owned(), error.message);
    }
}
