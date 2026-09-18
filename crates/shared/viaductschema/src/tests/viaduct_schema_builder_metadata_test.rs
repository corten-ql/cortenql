// Draft only. Source core/shared/viaductschema/src/test/kotlin/viaduct/graphql/schema/builder/ViaductSchemaBuilderMetadataTest.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 10
pub struct ViaductSchemaBuilderMetadataTest {

}

impl ViaductSchemaBuilderMetadataTest {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn local_metadata_overrides_copied_values_and_preserves_fallback_values(&self) {
        let inherited_key = HMap::key::of("inherited".to_owned());
        let local_key = HMap::key::of("local".to_owned());
        let inherited = HMap::Builder::new()::put(inherited_key, "inherited value".to_owned())::build();
        let state = BuilderElementState::new(ScalarTypeBuilder::new("Scalar".to_owned()));
        state.copy_holder(inherited);
        state.put(local_key, "local value".to_owned());
        let holder = state.build_holder();
        assert!(todo!("translate BinaryExpression at Kotlin line 25"));
        assert!(todo!("translate BinaryExpression at Kotlin line 26"));
        assert_false(todo!("translate BinaryExpression at Kotlin line 27"));
        assert_eq!("inherited value".to_owned(), holder[inherited_key]);
        assert_eq!("local value".to_owned(), holder[local_key]);
    }

    pub fn copying_metadata_after_a_local_value_fails(&self) {
        let state = BuilderElementState::new(ScalarTypeBuilder::new("Scalar".to_owned()));
        state.put(HMap::key::of("local".to_owned()), "local value".to_owned());
        let error = org.junit.jupiter.api.todo!("translate CallExpression at Kotlin line 38");
        assert_eq!("Cannot copy a holder after values have been added to ScalarTypeBuilder('Scalar')".to_owned(), error.message);
    }

    pub fn preserves_metadata_on_definitions_extensions_and_members(&self) {
        let metadata = HMap::key::of("metadata".to_owned());
        let schema = ViaductSchemaBuilder::new()::add_definition(DirectiveBuilder::new("marker".to_owned())::add_location(ViaductSchema::directive::location::field_definition))::add_definition(DirectiveBuilder::new("tag".to_owned())::add_argument(ArgumentBuilder::new("argument".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_applied_directive(applied_marker())::default_value(ViaductSchema::string_literal::of("default".to_owned()))::description("tag argument".to_owned())::put(metadata, "tag argument".to_owned()))::add_location(ViaductSchema::directive::location::field_definition)::repeatable(true)::description("tag directive".to_owned())::source_location(source("tag-base".to_owned()))::put(metadata, "tag directive".to_owned()))::add_definition(ScalarTypeBuilder::new("CustomScalar".to_owned())::add_applied_directive(applied_tag())::description("scalar".to_owned())::source_location(source("scalar-base".to_owned()))::put(metadata, "scalar".to_owned()))::add_definition(ScalarTypeExtensionBuilder::new("CustomScalar".to_owned())::add_applied_directive(applied_tag())::source_location(source("scalar-extension".to_owned())))::add_definition(EnumTypeBuilder::new("Status".to_owned())::add_value(EnumValueBuilder::new("ACTIVE".to_owned())::add_applied_directive(applied_tag())::description("active".to_owned())::put(metadata, "active".to_owned()))::add_applied_directive(applied_tag())::description("enum".to_owned())::source_location(source("enum-base".to_owned()))::put(metadata, "enum".to_owned()))::add_definition(EnumTypeExtensionBuilder::new("Status".to_owned())::add_value(EnumValueBuilder::new("INACTIVE".to_owned())::add_applied_directive(applied_tag())::description("inactive".to_owned())::put(metadata, "inactive".to_owned()))::add_applied_directive(applied_tag())::source_location(source("enum-extension".to_owned())))::add_definition(InterfaceTypeBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), TypeExprBuilder::new("ID".to_owned(), false))::add_applied_directive(applied_tag())::description("node id".to_owned())::put(metadata, "node id".to_owned()))::add_applied_directive(applied_tag())::description("interface".to_owned())::source_location(source("interface-base".to_owned()))::put(metadata, "interface".to_owned()))::add_definition(InterfaceTypeExtensionBuilder::new("Node".to_owned())::add_field(OutputFieldBuilder::new("label".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_applied_directive(applied_tag())::source_location(source("interface-extension".to_owned())))::add_definition(ObjectTypeBuilder::new("Query".to_owned())::add_interface("Node".to_owned())::add_field(OutputFieldBuilder::new("id".to_owned(), TypeExprBuilder::new("ID".to_owned(), false))::add_argument(ArgumentBuilder::new("format".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_applied_directive(applied_marker())::description("id format".to_owned())::put(metadata, "id format".to_owned()))::add_applied_directive(applied_tag())::description("query id".to_owned())::put(metadata, "query id".to_owned()))::add_applied_directive(applied_tag())::description("object".to_owned())::source_location(source("object-base".to_owned()))::put(metadata, "object".to_owned()))::add_definition(ObjectTypeExtensionBuilder::new("Query".to_owned())::add_field(OutputFieldBuilder::new("label".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_applied_directive(applied_tag())::source_location(source("object-extension".to_owned())))::add_definition(ObjectTypeBuilder::new("Other".to_owned()))::add_definition(UnionTypeBuilder::new("Result".to_owned())::add_member("Query".to_owned())::add_applied_directive(applied_tag())::description("union".to_owned())::source_location(source("union-base".to_owned()))::put(metadata, "union".to_owned()))::add_definition(UnionTypeExtensionBuilder::new("Result".to_owned())::add_member("Other".to_owned())::add_applied_directive(applied_tag())::source_location(source("union-extension".to_owned())))::add_definition(InputObjectTypeBuilder::new("Filter".to_owned())::add_field(InputFieldBuilder::new("term".to_owned(), TypeExprBuilder::new("String".to_owned()))::add_applied_directive(applied_tag())::default_value(ViaductSchema::string_literal::of("all".to_owned()))::description("filter term".to_owned())::put(metadata, "filter term".to_owned()))::add_applied_directive(applied_tag())::description("input".to_owned())::source_location(source("input-base".to_owned()))::put(metadata, "input".to_owned()))::add_definition(InputObjectTypeExtensionBuilder::new("Filter".to_owned())::add_field(InputFieldBuilder::new("limit".to_owned(), TypeExprBuilder::new("Int".to_owned())))::add_applied_directive(applied_tag())::source_location(source("input-extension".to_owned())))::build();
        let tag = schema.directives.get_value("tag".to_owned());
        assert!(tag.is_repeatable);
        assert_eq!(set_of(ViaductSchema::directive::location::field_definition), tag.allowed_locations);
        assert_eq!("tag directive".to_owned(), tag.description);
        assert_eq!(source("tag-base".to_owned()), tag.source_location);
        assert_eq!("tag directive".to_owned(), tag.holder[metadata]);
        let tag_argument = tag.args.single();
        assert_eq!("tag argument".to_owned(), tag_argument.description);
        assert_eq!("tag argument".to_owned(), tag_argument.holder[metadata]);
        assert!(tag_argument.has_default);
        assert_eq!(ViaductSchema::string_literal::of("default".to_owned()), tag_argument.default_value);
        assert_eq!("marker".to_owned(), tag_argument.applied_directives.single().name);
        assert_type_metadata(schema, "CustomScalar".to_owned(), "scalar".to_owned(), "scalar".to_owned(), metadata);
        assert_type_metadata(schema, "Status".to_owned(), "enum".to_owned(), "enum".to_owned(), metadata);
        assert_type_metadata(schema, "Node".to_owned(), "interface".to_owned(), "interface".to_owned(), metadata);
        assert_type_metadata(schema, "Query".to_owned(), "object".to_owned(), "object".to_owned(), metadata);
        assert_type_metadata(schema, "Result".to_owned(), "union".to_owned(), "union".to_owned(), metadata);
        assert_type_metadata(schema, "Filter".to_owned(), "input".to_owned(), "input".to_owned(), metadata);
        let status = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 187");
        assert_member_metadata(todo!("translate PostfixExpression at Kotlin line 188"), "active".to_owned(), "active".to_owned(), source("enum-base".to_owned()), metadata);
        assert_member_metadata(todo!("translate PostfixExpression at Kotlin line 189"), "inactive".to_owned(), "inactive".to_owned(), source("enum-extension".to_owned()), metadata);
        let node = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 191");
        assert_member_metadata(todo!("translate PostfixExpression at Kotlin line 192"), "node id".to_owned(), "node id".to_owned(), source("interface-base".to_owned()), metadata);
        let query = todo!("translate PostfixExpression at Kotlin line 194");
        let id = todo!("translate PostfixExpression at Kotlin line 195");
        assert_member_metadata(id, "query id".to_owned(), "query id".to_owned(), source("object-base".to_owned()), metadata);
        let format = id.args.single();
        assert_eq!("id format".to_owned(), format.description);
        assert_eq!("id format".to_owned(), format.holder[metadata]);
        assert_eq!("marker".to_owned(), format.applied_directives.single().name);
        let filter = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 202");
        let term = todo!("translate PostfixExpression at Kotlin line 203");
        assert_member_metadata(term, "filter term".to_owned(), "filter term".to_owned(), source("input-base".to_owned()), metadata);
        assert!(term.has_default);
        assert_eq!(ViaductSchema::string_literal::of("all".to_owned()), term.default_value);
    }

    pub fn nullable_metadata_setters_can_clear_earlier_values(&self) {
        let scalar = ScalarTypeBuilder::new("Scalar".to_owned())::description("stale".to_owned())::description(None)::source_location(source("stale".to_owned()))::source_location(None);
        let schema = ViaductSchemaBuilder::new(None, true)::add_definition(scalar)::build();
        assert_eq!(None, schema.types.get_value("Scalar".to_owned()).description);
        assert_eq!(None, schema.types.get_value("Scalar".to_owned()).source_location);
    }

    fn assert_type_metadata(&self, schema: ViaductSchema, name: String, description: String, holder_value: String, metadata: Key<String>) {
        let type_ = schema.types.get_value(name);
        assert_eq!(description, type_.description);
        assert_eq!(holder_value, type_.holder[metadata]);
        assert_eq!(source(format!("{}-base", description)), type_.source_location);
        let extensions = type_.extensions.to_list();
        assert_eq!(2, extensions.len());
        assert!(extensions[0].is_base);
        assert_eq!(source(format!("{}-base", description)), extensions[0].source_location);
        assert_eq!("tag".to_owned(), extensions[0].applied_directives.single().name);
        assert_false(extensions[1].is_base);
        assert_eq!(source(format!("{}-extension", description)), extensions[1].source_location);
        assert_eq!("tag".to_owned(), extensions[1].applied_directives.single().name);
    }

    fn assert_member_metadata(&self, def: Def, description: String, holder_value: String, source_location: SourceLocation, metadata: Key<String>) {
        assert_eq!(description, def.description);
        assert_eq!(holder_value, def.holder[metadata]);
        assert_eq!(source_location, def.source_location);
        assert_eq!("tag".to_owned(), def.applied_directives.single().name);
    }

    fn applied_marker(&self) -> Inferred { AppliedDirectiveBuilder::new("marker".to_owned()) }

    fn applied_tag(&self) -> Inferred { AppliedDirectiveBuilder::new("tag".to_owned()) }

    fn source(&self, name: String) -> Inferred { ViaductSchema::SourceLocation::new(name) }
}
