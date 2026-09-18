// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/test/ViaductReverseSchemaContract.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_reverse_schema::ViaductReverseSchema;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 10
pub trait ViaductReverseSchemaContract {
    fn create_reverse_schema(&self, sdl: String) -> ViaductReverseSchema;
    fn field_type_reference_produces_inbound_field(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 51").trim_indent());
        let baz = todo!("translate PostfixExpression at Kotlin line 57");
        let fields = rev.inbound_fields(baz);
        assert_eq!(1, fields.len(), "inboundFields(Baz)".to_owned());
        assert_eq!("bar".to_owned(), fields.first().name);
        assert!(rev.inbound_defs(baz).todo!("translate CallExpression at Kotlin line 63"));
    }
    fn field_type_references_across_scalar_enum_object_interface_input_union_targets(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 69").trim_indent());
        todo!("translate ForExpression at Kotlin line 87");
        let input = todo!("translate PostfixExpression at Kotlin line 95");
        assert!(rev.inbound_field_args(input).is_not_empty(), "inboundFieldArgs(In)".to_owned());
    }
    fn field_arg_type_reference_produces_inbound_field_arg(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 102").trim_indent());
        let filter = todo!("translate PostfixExpression at Kotlin line 107");
        let args = rev.inbound_field_args(filter);
        assert_eq!(1, args.len());
        assert_eq!("filter".to_owned(), args.first().name);
    }
    fn directive_arg_type_reference_produces_inbound_directive_arg(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 116").trim_indent());
        let config = todo!("translate PostfixExpression at Kotlin line 122");
        let args = rev.inbound_directive_args(config);
        assert_eq!(1, args.len());
        assert_eq!("config".to_owned(), args.first().name);
    }
    fn list_and_nullable_type_expressions_reference_base_type(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 131").trim_indent());
        let foo = todo!("translate PostfixExpression at Kotlin line 141");
        let field_names = rev.inbound_fields(foo).todo!("translate CallExpression at Kotlin line 142").to_set();
        assert_eq!(set_of("nullable".to_owned(), "nonNull".to_owned(), "list".to_owned(), "listNonNull".to_owned()), field_names);
    }
    fn object_implementing_interface_produces_inbound_type_def(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 153").trim_indent());
        let node = todo!("translate PostfixExpression at Kotlin line 159");
        let type_defs = rev.inbound_type_defs(node);
        assert_eq!(1, type_defs.len());
        assert_eq!("User".to_owned(), type_defs.first().name);
    }
    fn object_implementing_multiple_interfaces(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 168").trim_indent());
        let a = todo!("translate PostfixExpression at Kotlin line 175");
        let b = todo!("translate PostfixExpression at Kotlin line 176");
        assert_eq!(set_of("Obj".to_owned()), rev.inbound_type_defs(a).todo!("translate CallExpression at Kotlin line 177").to_set());
        assert_eq!(set_of("Obj".to_owned()), rev.inbound_type_defs(b).todo!("translate CallExpression at Kotlin line 178").to_set());
    }
    fn interface_implementing_interface_syntactic_vs_semantic(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 184").trim_indent());
        let base = todo!("translate PostfixExpression at Kotlin line 191");
        let type_def_names = rev.inbound_type_defs(base).todo!("translate CallExpression at Kotlin line 192").to_set();
        assert!(type_def_names.contains("Sub".to_owned()), "Sub should be in inboundTypeDefs(Base)".to_owned());
        assert!(type_def_names.contains("Obj".to_owned()), "Obj should be in inboundTypeDefs(Base)".to_owned());
    }
    fn extension_adding_implements_clause(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 201").trim_indent());
        let named = todo!("translate PostfixExpression at Kotlin line 209");
        assert_eq!(set_of("User".to_owned()), rev.inbound_type_defs(named).todo!("translate CallExpression at Kotlin line 212").to_set());
    }
    fn union_members_produce_inbound_type_defs_on_the_member_objects(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 223").trim_indent());
        let cat = todo!("translate PostfixExpression at Kotlin line 230");
        let dog = todo!("translate PostfixExpression at Kotlin line 231");
        assert_eq!(set_of("Pet".to_owned()), rev.inbound_type_defs(cat).todo!("translate CallExpression at Kotlin line 232").to_set());
        assert_eq!(set_of("Pet".to_owned()), rev.inbound_type_defs(dog).todo!("translate CallExpression at Kotlin line 233").to_set());
    }
    fn union_extension_adding_members(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 239").trim_indent());
        let b = todo!("translate PostfixExpression at Kotlin line 247");
        assert_eq!(set_of("U".to_owned()), rev.inbound_type_defs(b).todo!("translate CallExpression at Kotlin line 248").to_set());
    }
    fn object_in_multiple_unions(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 254").trim_indent());
        let a = todo!("translate PostfixExpression at Kotlin line 262");
        let union_names = rev.inbound_type_defs(a).todo!("translate CallExpression at Kotlin line 263").to_set();
        assert_eq!(set_of("U1".to_owned(), "U2".to_owned()), union_names);
    }
    fn directive_applied_to_type_definitions(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 274").trim_indent());
        let d = todo!("translate PostfixExpression at Kotlin line 285");
        let names = rev.inbound_defs(d).todo!("translate CallExpression at Kotlin line 286").to_set();
        assert_eq!(set_of("S".to_owned(), "E".to_owned(), "I".to_owned(), "Iface".to_owned(), "Obj".to_owned(), "U".to_owned()), names);
    }
    fn directive_applied_to_field_and_field_arg(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 293").trim_indent());
        let d = todo!("translate PostfixExpression at Kotlin line 298");
        let defs = rev.inbound_defs(d);
        assert!(defs.todo!("translate CallExpression at Kotlin line 300"), "field".to_owned());
        assert!(defs.todo!("translate CallExpression at Kotlin line 301"), "arg".to_owned());
    }
    fn directive_applied_to_enum_value(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 307").trim_indent());
        let d = todo!("translate PostfixExpression at Kotlin line 313");
        let defs = rev.inbound_defs(d);
        assert!(defs.todo!("translate CallExpression at Kotlin line 316"), "V1 should reference @d".to_owned());
        assert!(defs.todo!("translate CallExpression at Kotlin line 320"), "V2 should not reference @d".to_owned());
    }
    fn directive_application_on_directive_arg(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 328").trim_indent());
        let meta = todo!("translate PostfixExpression at Kotlin line 334");
        let validated = todo!("translate PostfixExpression at Kotlin line 335");
        let min_arg = validated.args.todo!("translate CallExpression at Kotlin line 336");
        assert!(rev.inbound_defs(meta).todo!("translate CallExpression at Kotlin line 339"), "@validated.min should appear in inboundDefs(@meta)".to_owned());
    }
    fn directive_arg_type_reference_to_enum_produces_inbound_directive_arg(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 348").trim_indent());
        let status = todo!("translate PostfixExpression at Kotlin line 354");
        let args = rev.inbound_directive_args(status);
        assert_eq!(1, args.len(), "directive arg should reference Status".to_owned());
        assert_eq!("status".to_owned(), args.first().name);
    }
    fn repeatable_directive_applied_multiple_times(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 363").trim_indent());
        let tag = todo!("translate PostfixExpression at Kotlin line 368");
        let defs = rev.inbound_defs(tag);
        assert_eq!(1, defs.len(), "field should appear once despite two @tag applications".to_owned());
        assert!(todo!("translate IsExpression at Kotlin line 372"));
    }
    fn inbound_defs_is_union_of_all_filtered_methods(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 382").trim_indent());
        let i = todo!("translate PostfixExpression at Kotlin line 391");
        let all_inbound = rev.inbound_defs(i).to_set();
        let fields = rev.inbound_fields(i).to_set();
        let field_args = rev.inbound_field_args(i).to_set();
        let directive_args = rev.inbound_directive_args(i).to_set();
        let type_defs = rev.inbound_type_defs(i).to_set();
        let reassembled = fields + field_args + directive_args + type_defs;
        assert_eq!(all_inbound, reassembled, "inboundDefs should equal union of filtered methods".to_owned());
    }
    fn empty_results_for_target_with_no_inbound_references(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 409").trim_indent());
        let orphan = todo!("translate PostfixExpression at Kotlin line 414");
        assert!(rev.inbound_defs(orphan).is_empty());
        assert!(rev.inbound_fields(orphan).is_empty());
        assert!(rev.inbound_type_defs(orphan).is_empty());
    }
    fn empty_results_for_structurally_meaningless_queries(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 423").trim_indent());
        let field = todo!("translate PostfixExpression at Kotlin line 427");
        assert!(rev.inbound_fields(field).is_empty());
        assert!(rev.inbound_field_args(field).is_empty());
        assert!(rev.inbound_type_defs(field).is_empty());
    }
    fn field_reference_collapses_to_containing_record(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 441").trim_indent());
        let baz = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 447");
        let refs = rev.referencing_top_level_defs(baz);
        assert_eq!(set_of("Foo".to_owned()), refs.todo!("translate CallExpression at Kotlin line 449").to_set());
    }
    fn field_arg_reference_collapses_to_containing_record_two_hops(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 455").trim_indent());
        let filter = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 460");
        let refs = rev.referencing_top_level_defs(filter);
        assert_eq!(set_of("Query".to_owned()), refs.todo!("translate CallExpression at Kotlin line 462").to_set());
    }
    fn directive_arg_reference_collapses_to_containing_directive(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 468").trim_indent());
        let config = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 474");
        let refs = rev.referencing_top_level_defs(config);
        assert_eq!(set_of("d".to_owned()), refs.todo!("translate CallExpression at Kotlin line 476").to_set());
    }
    fn implements_reference_collapses_to_itself(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 482").trim_indent());
        let node = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 488");
        let refs = rev.referencing_top_level_defs(node);
        assert!(refs.todo!("translate CallExpression at Kotlin line 490").contains("User".to_owned()));
    }
    fn union_membership_reference_collapses_to_itself(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 496").trim_indent());
        let cat = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 502");
        let refs = rev.referencing_top_level_defs(cat);
        assert_eq!(set_of("Pet".to_owned()), refs.todo!("translate CallExpression at Kotlin line 504").to_set());
    }
    fn enum_value_directive_application_collapses_to_containing_enum(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 510").trim_indent());
        let d = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 516");
        let refs = rev.referencing_top_level_defs(d);
        assert_eq!(set_of("E".to_owned()), refs.todo!("translate CallExpression at Kotlin line 518").to_set());
    }
    fn deduplication_multiple_fields_of_same_record_referencing_same_target(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 524").trim_indent());
        let target = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 530");
        let refs = rev.referencing_top_level_defs(target);
        assert_eq!(1, refs.len(), "Source should appear only once despite 3 fields referencing Target".to_owned());
        assert_eq!("Source".to_owned(), refs.first().name);
    }
    fn viaduct_schema_empty_produces_a_valid_reverse_schema(&self) {
        let rev = ViaductReverseSchema::from(ViaductSchema::empty);
        assert!(todo!("translate BinaryExpression at Kotlin line 546"));
    }
    fn unreferenced_type_has_empty_reverse_results_for_all_methods(&self) {
        let rev = create_reverse_schema("type Query { f: String }".to_owned());
        let query = todo!("translate PostfixExpression at Kotlin line 552");
        assert!(rev.inbound_defs(query).is_empty(), "inboundDefs should be empty for unreferenced type".to_owned());
        assert!(rev.inbound_fields(query).is_empty(), "inboundFields should be empty".to_owned());
        assert!(rev.inbound_field_args(query).is_empty(), "inboundFieldArgs should be empty".to_owned());
        assert!(rev.inbound_directive_args(query).is_empty(), "inboundDirectiveArgs should be empty".to_owned());
        assert!(rev.inbound_type_defs(query).is_empty(), "inboundTypeDefs should be empty".to_owned());
        assert!(rev.referencing_top_level_defs(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 560")).is_empty(), "referencingTopLevelDefs should be empty".to_owned());
    }
    fn self_referential_type(&self) {
        let rev = create_reverse_schema(todo!("translate StringTemplateExpression at Kotlin line 568").trim_indent());
        let node = todo!("translate PostfixExpression at Kotlin line 573");
        let fields = rev.inbound_fields(node);
        assert!(fields.todo!("translate CallExpression at Kotlin line 576"));
        let refs = rev.referencing_top_level_defs(todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 579"));
        assert!(refs.todo!("translate CallExpression at Kotlin line 580"));
    }
    fn inbound_defs_throws_for_def_from_different_schema(&self) {
        let rev = create_reverse_schema("type Query { f: String }".to_owned());
        let other_rev = create_reverse_schema("type Other { x: Int }\ntype Query { o: Other }".to_owned());
        let other_type = todo!("translate PostfixExpression at Kotlin line 591");
        todo!("translate CallExpression at Kotlin line 592");
    }
    fn inbound_fields_throws_for_def_from_different_schema(&self) {
        let rev = create_reverse_schema("type Query { f: String }".to_owned());
        let other_rev = create_reverse_schema("type Other { x: Int }\ntype Query { o: Other }".to_owned());
        let other_type = todo!("translate PostfixExpression at Kotlin line 599");
        todo!("translate CallExpression at Kotlin line 600");
    }
    fn referencing_top_level_defs_throws_for_def_from_different_schema(&self) {
        let rev = create_reverse_schema("type Query { f: String }".to_owned());
        let other_rev = create_reverse_schema("type Other { x: Int }\ntype Query { o: Other }".to_owned());
        let other_type = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 607");
        todo!("translate CallExpression at Kotlin line 608");
    }
}
