// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/builder/ViaductSchemaBuilderFilteredCopyTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::tests::schema_diff::SchemaDiff;
use vd_shared_utils::h_map::HMap;

// Kotlin line 13
pub struct ViaductSchemaBuilderFilteredCopyTest {
    metadata: Inferred,
}

impl ViaductSchemaBuilderFilteredCopyTest {
    pub fn new() -> Self {
        Self { metadata: HMap::key::of("metadata".to_owned()) }
    }

    pub fn all_accept_copy_preserves_schema_structure_and_metadata(&self) {
        let source = source_schema();
        let copy = ViaductSchemaBuilder::filtered_copy(source, todo!("translate ObjectLiteralExpression at Kotlin line 22"))::build();
        SchemaDiff::new(source, copy)::diff()::assert_empty();
        assert_eq!("Read".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 26"));
        assert_eq!("Write".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 27"));
        assert_eq!("Watch".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 28"));
        let source_tag = source.directives.get_value("tag".to_owned());
        let copied_tag = copy.directives.get_value("tag".to_owned());
        assert_eq!(source_tag.description, copied_tag.description);
        assert_eq!(source_tag.is_repeatable, copied_tag.is_repeatable);
        assert_eq!(source_tag.allowed_locations, copied_tag.allowed_locations);
        assert_same(source_tag.holder, copied_tag.holder);
        assert_same(source_tag.args.single().holder, copied_tag.args.single().holder);
        let source_read = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 38");
        let copied_read = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 39");
        assert_eq!(source_read.description, copied_read.description);
        assert_same(source_read.holder, copied_read.holder);
        assert_eq!(source_read.extensions.todo!("translate CallExpression at Kotlin line 43"), copied_read.extensions.todo!("translate CallExpression at Kotlin line 44"));
        assert_same(todo!("translate PostfixExpression at Kotlin line 46").holder, todo!("translate PostfixExpression at Kotlin line 46").holder);
        assert_same(todo!("translate PostfixExpression at Kotlin line 48").args.todo!("translate CallExpression at Kotlin line 48").holder, todo!("translate PostfixExpression at Kotlin line 49").args.todo!("translate CallExpression at Kotlin line 49").holder);
    }

    pub fn filtering_is_hierarchical_and_filters_applied_directives_at_their_owners(&self) {
        let source = source_schema();
        let visited_fields = vec![];
        let filter = todo!("translate ObjectLiteralExpression at Kotlin line 58");
        let copy = ViaductSchemaBuilder::filtered_copy(source, filter)::build();
        assert_false(todo!("translate BinaryExpression at Kotlin line 91"));
        assert!(todo!("translate BinaryExpression at Kotlin line 92"));
        assert!(todo!("translate BinaryExpression at Kotlin line 93"));
        let read = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 95");
        assert_eq!(vec!["id".to_owned(), "search".to_owned(), "extensionField".to_owned()], read.fields.todo!("translate CallExpression at Kotlin line 96"));
        assert_eq!(vec!["keep".to_owned()], todo!("translate PostfixExpression at Kotlin line 97").args.todo!("translate CallExpression at Kotlin line 97"));
        assert_eq!(vec!["tag".to_owned()], read.applied_directives.todo!("translate CallExpression at Kotlin line 98"));
        assert_eq!(vec!["tag".to_owned()], todo!("translate PostfixExpression at Kotlin line 99").applied_directives.todo!("translate CallExpression at Kotlin line 99"));
        assert_eq!(vec!["tag".to_owned()], todo!("translate PostfixExpression at Kotlin line 102").args.single().applied_directives.todo!("translate CallExpression at Kotlin line 102"));
        assert_eq!(ViaductSchema::null, todo!("translate PostfixExpression at Kotlin line 104").args.single().default_value);
        let role = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 106");
        assert_eq!(vec!["ADMIN".to_owned(), "USER".to_owned()], role.values.todo!("translate CallExpression at Kotlin line 107"));
        assert_eq!(vec!["tag".to_owned()], role.applied_directives.todo!("translate CallExpression at Kotlin line 108"));
        assert_eq!(vec!["tag".to_owned()], todo!("translate PostfixExpression at Kotlin line 109").applied_directives.todo!("translate CallExpression at Kotlin line 109"));
        assert_eq!(vec!["tag".to_owned(), "tag".to_owned()], copy.types.get_value("Date".to_owned()).applied_directives.todo!("translate CallExpression at Kotlin line 110"));
        assert_eq!(vec!["tag".to_owned()], copy.types.get_value("Filter".to_owned()).applied_directives.todo!("translate CallExpression at Kotlin line 111"));
        assert_eq!(vec!["tag".to_owned()], copy.types.get_value("Node".to_owned()).applied_directives.todo!("translate CallExpression at Kotlin line 112"));
        assert_eq!(vec!["BaseNode".to_owned()], (todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 115")).supers.todo!("translate CallExpression at Kotlin line 115"));
        assert_eq!(vec!["tag".to_owned()], copy.types.get_value("Result".to_owned()).applied_directives.todo!("translate CallExpression at Kotlin line 117"));
        assert_eq!(vec!["tag".to_owned()], copy.directives.get_value("tag".to_owned()).args.single().applied_directives.todo!("translate CallExpression at Kotlin line 120"));
        assert!(copy.directives.get_value("unused".to_owned()).args.is_empty());
    }

    pub fn type_applied_directives_retain_their_extension_owner(&self) {
        let source = source_schema();
        let visited_extensions = vec![];
        let filter = todo!("translate ObjectLiteralExpression at Kotlin line 130");
        let copy = ViaductSchemaBuilder::filtered_copy(source, filter)::build();
        let date = copy.types.get_value("Date".to_owned());
        let base = date.extensions.todo!("translate CallExpression at Kotlin line 153");
        let extension = date.extensions.todo!("translate CallExpression at Kotlin line 154");
        assert_eq!(vec!["tag".to_owned(), "remove".to_owned()], base.applied_directives.todo!("translate CallExpression at Kotlin line 156"));
        assert!(extension.applied_directives.is_empty());
        assert!(todo!("translate BinaryExpression at Kotlin line 158"));
        assert!(todo!("translate BinaryExpression at Kotlin line 159"));
    }

    pub fn filtered_named_definitions_can_be_replaced_without_changing_references(&self) {
        let source = source_schema();
        let filter = todo!("translate ObjectLiteralExpression at Kotlin line 166");
        let copy = ViaductSchemaBuilder::filtered_copy(source, filter)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(DirectiveBuilder::new("tag".to_owned())::add_argument(ArgumentBuilder::new("label".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_location(ViaductSchema::directive::location::field_definition)::add_location(ViaductSchema::directive::location::object)::add_location(ViaductSchema::directive::location::argument_definition)::add_location(ViaductSchema::directive::location::enum_value))::add_definition(EnumTypeBuilder::new("Role".to_owned())::add_value(EnumValueBuilder::new("ADMIN".to_owned()))::add_value(EnumValueBuilder::new("USER".to_owned()))::add_value(EnumValueBuilder::new("GUEST".to_owned())))::add_definition(UnionTypeBuilder::new("Result".to_owned())::add_member("Read".to_owned())::add_member("Other".to_owned()))::add_definition(InputObjectTypeBuilder::new("Filter".to_owned())::add_field(InputFieldBuilder::new("term".to_owned(), TypeExprBuilder::new("String".to_owned()))))::add_definition(InterfaceTypeBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), TypeExprBuilder::new("ID".to_owned(), false))))::build();
        let read = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 228");
        assert_eq!(vec!["Node".to_owned()], read.supers.todo!("translate CallExpression at Kotlin line 229"));
        assert_eq!("String".to_owned(), todo!("translate PostfixExpression at Kotlin line 230").type_.base_type_def.name);
        assert_eq!("tag".to_owned(), todo!("translate PostfixExpression at Kotlin line 231").applied_directives.first().name);
    }

    pub fn every_reference_and_extension_add_operation_can_be_filtered(&self) {
        let source = source_schema();
        let visited_fields = vec![];
        let visited_enum_values = vec![];
        let filter = todo!("translate ObjectLiteralExpression at Kotlin line 240");
        let copy = ViaductSchemaBuilder::filtered_copy(source, filter)::build();
        assert_false(todo!("translate BinaryExpression at Kotlin line 277"));
        assert_eq!(1, copy.types.get_value("Date".to_owned()).extensions.len());
        let role = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 282");
        assert_eq!(vec!["ADMIN".to_owned(), "USER".to_owned()], role.values.todo!("translate CallExpression at Kotlin line 283"));
        assert_false(todo!("translate BinaryExpression at Kotlin line 284"));
        let input = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 286");
        assert_eq!(vec!["term".to_owned()], input.fields.todo!("translate CallExpression at Kotlin line 287"));
        assert_false(todo!("translate BinaryExpression at Kotlin line 288"));
        let node = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 290");
        assert!(node.supers.is_empty());
        assert_eq!(vec!["id".to_owned()], node.fields.todo!("translate CallExpression at Kotlin line 292"));
        assert_false(todo!("translate BinaryExpression at Kotlin line 293"));
        let read = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 295");
        assert!(read.supers.is_empty());
        assert_false(todo!("translate BinaryExpression at Kotlin line 297"));
        let copied_tag = todo!("translate PostfixExpression at Kotlin line 298").applied_directives.todo!("translate CallExpression at Kotlin line 298");
        assert_eq!(ViaductSchema::string_literal::of("copied".to_owned()), copied_tag.arguments.get_value("label".to_owned()));
        let result = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 304");
        assert!(result.possible_object_types.is_empty());
        assert_eq!(1, result.extensions.len());
    }

    pub fn filtered_directive_arguments_can_be_replaced_before_build(&self) {
        let filter = todo!("translate ObjectLiteralExpression at Kotlin line 312");
        todo!("translate CallExpression at Kotlin line 316");
        let copy = ViaductSchemaBuilder::filtered_copy(source_schema(), filter)::add_definition(DirectiveBuilder::new("tag".to_owned())::add_argument(ArgumentBuilder::new("label".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_location(ViaductSchema::directive::location::field_definition)::add_location(ViaductSchema::directive::location::object)::add_location(ViaductSchema::directive::location::argument_definition)::add_location(ViaductSchema::directive::location::enum_value))::build();
        assert_eq!("label".to_owned(), copy.directives.get_value("tag".to_owned()).args.single().name);
    }

    pub fn filtered_optional_roots_can_be_removed(&self) {
        let filter = todo!("translate ObjectLiteralExpression at Kotlin line 338");
        let copy = ViaductSchemaBuilder::filtered_copy(source_schema(), filter)::build();
        assert_eq!("Read".to_owned(), todo!("translate SafeQualifiedExpression at Kotlin line 347"));
        assert_eq!(None, copy.mutation_type_def);
        assert_eq!(None, copy.subscription_type_def);
    }

    pub fn filtering_a_type_used_by_multiple_roots_clears_every_matching_root(&self) {
        let source = ViaductSchemaBuilder::new("Root".to_owned(), "Root".to_owned(), true)::add_definition(ObjectTypeBuilder::new("Root".to_owned()))::build();
        let filter = todo!("translate ObjectLiteralExpression at Kotlin line 361");
        let copy = ViaductSchemaBuilder::filtered_copy(source, filter)::build();
        assert_eq!(None, copy.query_type_def);
        assert_eq!(None, copy.mutation_type_def);
    }

    fn source_schema(&self) -> ViaductSchema { ViaductSchemaBuilder::new("Read".to_owned(), "Write".to_owned(), "Watch".to_owned(), true)::add_definition(ScalarTypeBuilder::new("String".to_owned()))::add_definition(ScalarTypeBuilder::new("Int".to_owned()))::add_definition(ScalarTypeBuilder::new("ID".to_owned()))::add_definition(DirectiveBuilder::new("tag".to_owned())::add_argument(ArgumentBuilder::new("label".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_applied_directive(tag())::add_applied_directive(remove())::description("tag label".to_owned())::put(self.metadata, "tag argument".to_owned()))::add_location(ViaductSchema::directive::location::field_definition)::add_location(ViaductSchema::directive::location::object)::add_location(ViaductSchema::directive::location::argument_definition)::add_location(ViaductSchema::directive::location::enum_value)::repeatable(true)::description("tag directive".to_owned())::source_location(source("tag".to_owned()))::put(self.metadata, "tag".to_owned()))::add_definition(DirectiveBuilder::new("remove".to_owned())::add_location(ViaductSchema::directive::location::field_definition)::add_location(ViaductSchema::directive::location::object)::add_location(ViaductSchema::directive::location::argument_definition)::add_location(ViaductSchema::directive::location::enum_value))::add_definition(DirectiveBuilder::new("unused".to_owned())::add_argument(ArgumentBuilder::new("drop".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_location(ViaductSchema::directive::location::field_definition))::add_definition(ScalarTypeBuilder::new("Date".to_owned())::add_applied_directive(tag())::add_applied_directive(remove())::description("date".to_owned())::source_location(source("date-base".to_owned())))::add_definition(ScalarTypeExtensionBuilder::new("Date".to_owned())::add_applied_directive(tag())::source_location(source("date-extension".to_owned())))::add_definition(EnumTypeBuilder::new("Role".to_owned())::add_value(EnumValueBuilder::new("ADMIN".to_owned())::add_applied_directive(tag())::add_applied_directive(remove()))::add_value(EnumValueBuilder::new("USER".to_owned()))::add_applied_directive(tag())::add_applied_directive(remove())::description("role".to_owned())::source_location(source("role-base".to_owned())))::add_definition(EnumTypeExtensionBuilder::new("Role".to_owned())::add_value(EnumValueBuilder::new("GUEST".to_owned()))::source_location(source("role-extension".to_owned())))::add_definition(InputObjectTypeBuilder::new("Filter".to_owned())::add_field(InputFieldBuilder::new("term".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_applied_directive(tag())::add_applied_directive(remove())::default_value(ViaductSchema::string_literal::of("all".to_owned())))::add_applied_directive(tag())::add_applied_directive(remove())::source_location(source("filter-base".to_owned())))::add_definition(InputObjectTypeExtensionBuilder::new("Filter".to_owned())::add_field(InputFieldBuilder::new("limit".to_owned(), TypeExprBuilder::new("Int".to_owned())))::source_location(source("filter-extension".to_owned())))::add_definition(InterfaceTypeBuilder::new("BaseNode".to_owned())::source_location(source("base-node".to_owned())))::add_definition(InterfaceTypeBuilder::new("Node".to_owned())::add_interface("BaseNode".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), TypeExprBuilder::new("ID".to_owned(), false)))::add_applied_directive(tag())::add_applied_directive(remove())::source_location(source("node-base".to_owned())))::add_definition(InterfaceTypeExtensionBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("label".to_owned(), TypeExprBuilder::new("String".to_owned())))::source_location(source("node-extension".to_owned())))::add_definition(ObjectTypeBuilder::new("Read".to_owned())::add_interface("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), TypeExprBuilder::new("ID".to_owned(), false)))::add_field(OutputFieldBuilder::new("search".to_owned(), TypeExprBuilder::new("String".to_owned(), false)::list(true)::list(false))::add_argument(ArgumentBuilder::new("keep".to_owned(), TypeExprBuilder::new("Filter".to_owned()))::add_applied_directive(tag())::add_applied_directive(remove())::default_value(ViaductSchema::null)::put(self.metadata, "keep argument".to_owned()))::add_argument(ArgumentBuilder::new("remove".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_applied_directive(tag())::add_applied_directive(remove())::description("search".to_owned())::put(self.metadata, "search".to_owned()))::add_field(OutputFieldBuilder::new("discarded".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_argument(ArgumentBuilder::new("unvisited".to_owned(), TypeExprBuilder::new("String".to_owned()))))::add_applied_directive(tag())::add_applied_directive(remove())::description("read".to_owned())::source_location(source("read-base".to_owned()))::put(self.metadata, "read".to_owned()))::add_definition(ObjectTypeExtensionBuilder::new("Read".to_owned())::add_field(OutputFieldBuilder::new("extensionField".to_owned(), TypeExprBuilder::new("String".to_owned())))::source_location(source("read-extension".to_owned())))::add_definition(ObjectTypeBuilder::new("Write".to_owned())::add_field(OutputFieldBuilder::new("write".to_owned(), TypeExprBuilder::new("String".to_owned()))))::add_definition(ObjectTypeBuilder::new("Watch".to_owned())::add_field(OutputFieldBuilder::new("watch".to_owned(), TypeExprBuilder::new("String".to_owned()))))::add_definition(ObjectTypeBuilder::new("Hidden".to_owned())::add_field(OutputFieldBuilder::new("unvisited".to_owned(), TypeExprBuilder::new("String".to_owned()))))::add_definition(ObjectTypeBuilder::new("Other".to_owned()))::add_definition(UnionTypeBuilder::new("Result".to_owned())::add_member("Read".to_owned())::add_applied_directive(tag())::add_applied_directive(remove())::source_location(source("result-base".to_owned())))::add_definition(UnionTypeExtensionBuilder::new("Result".to_owned())::add_member("Other".to_owned())::source_location(source("result-extension".to_owned())))::build() }

    fn tag(&self) -> Inferred { AppliedDirectiveBuilder::new("tag".to_owned())::add_argument("label".to_owned(), ViaductSchema::string_literal::of("copied".to_owned())) }

    fn remove(&self) -> Inferred { AppliedDirectiveBuilder::new("remove".to_owned()) }

    fn source(&self, name: String) -> Inferred { ViaductSchema::SourceLocation::new(name) }
}
