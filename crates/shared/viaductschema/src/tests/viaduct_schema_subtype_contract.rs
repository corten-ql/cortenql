// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/test/ViaductSchemaSubtypeContract.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 17
pub struct ViaductSchemaSubtypeContract {
    pub skip_extension_tests: bool,
    missing_classes: Inferred,
    pub classes: HashMap<String, KClass<KotlinAny>>,
}

impl ViaductSchemaSubtypeContract {
    pub fn new() -> Self {
        Self { skip_extension_tests: false, missing_classes: vec![], classes: todo!("translate CallExpression at Kotlin line 78") }
    }

    pub fn get_schema_class(&self) -> KClass<KotlinAny> { todo!("missing body at Kotlin line 54") }

    pub fn no_missing_classes(&self) {
        assert!(no_missing_classes(), format!("Missing classes: {}", self.missing_classes));
    }

    pub fn no_missing_classes(&self) -> Inferred { self.missing_classes.is_empty() }

    pub fn kclass(&self, name: String) -> KClass<KotlinAny> { todo!("translate SafeQualifiedExpression at Kotlin line 103").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 103")) }

    pub fn api_kclass(&self, name: String) -> KClass<KotlinAny> { todo!("translate ClassLiteralExpression at Kotlin line 106").nested_classes.todo!("translate CallExpression at Kotlin line 106").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 107")) }

    pub fn containing_def_of_directive_arg_is_expected_subtype_of_directive(&self) {
        assert_is_subtype(return_type("DirectiveArg.containingDef".to_owned()), "Directive".to_owned());
    }

    pub fn containing_def_of_field_arg_is_expected_subtype_of_field(&self) {
        assert_is_subtype(return_type("FieldArg.containingDef".to_owned()), "Field".to_owned());
    }

    pub fn args_of_field_are_of_the_expected_subtype(&self) {
        assert_is_subtype(return_type("Field.args".to_owned()).element_type(), "Arg".to_owned());
    }

    pub fn args_of_directive_are_of_the_expected_subtype(&self) {
        assert_is_subtype(return_type("Directive.args".to_owned()).element_type(), "Arg".to_owned());
    }

    pub fn types_map_of_schema_class_has_expected_type_params(&self) {
        let expected_type = todo!("translate ClassLiteralExpression at Kotlin line 141").create_type(vec![KTypeProjection::new(KVariance::invariant, todo!("translate ClassLiteralExpression at Kotlin line 144").star_projected_type), KTypeProjection::new(KVariance::invariant, kclass("Directive".to_owned()).star_projected_type)]);
        assert_is_subtype(return_type("SubjectClass.directives".to_owned()), expected_type);
    }

    pub fn entries_of_schame_class_are_of_the_expected_subtype(&self) {
        let expected_type = todo!("translate ClassLiteralExpression at Kotlin line 155").create_type(vec![KTypeProjection::new(KVariance::invariant, todo!("translate ClassLiteralExpression at Kotlin line 158").star_projected_type), KTypeProjection::new(KVariance::invariant, kclass("TypeDef".to_owned()).star_projected_type)]);
        assert_is_subtype(return_type("SubjectClass.types".to_owned()), expected_type);
    }

    pub fn def_class_hierarchy_is_correct(&self) {
        assert_is_subtype("TopLevelDef".to_owned(), "Def".to_owned());
        assert_is_subtype("Directive".to_owned(), "TopLevelDef".to_owned());
        assert_is_subtype("TypeDef".to_owned(), "TopLevelDef".to_owned());
        assert_is_subtype("EnumValue".to_owned(), "Def".to_owned());
        assert_is_subtype("Field".to_owned(), "Def".to_owned());
        assert_is_subtype("ObjectField".to_owned(), "Field".to_owned());
        assert_is_subtype("HasDefaultValue".to_owned(), "Def".to_owned());
        assert_is_subtype("DirectiveArg".to_owned(), "HasDefaultValue".to_owned());
        assert_is_subtype("FieldArg".to_owned(), "HasDefaultValue".to_owned());
        assert_is_subtype("Field".to_owned(), "HasDefaultValue".to_owned());
        assert_is_subtype("DirectiveArg".to_owned(), "Arg".to_owned());
        assert_is_subtype("FieldArg".to_owned(), "Arg".to_owned());
        assert_is_subtype("Record".to_owned(), "Def".to_owned());
        assert_is_subtype("Enum".to_owned(), "SimpleTypeDef".to_owned());
        assert_is_subtype("Input".to_owned(), "TypeDef".to_owned());
        assert_is_subtype("Input".to_owned(), "Record".to_owned());
        assert_is_subtype("Input".to_owned(), "InputTypeDef".to_owned());
        assert_is_subtype("Interface".to_owned(), "Record".to_owned());
        assert_is_subtype("Interface".to_owned(), "TypeDef".to_owned());
        assert_is_subtype("Interface".to_owned(), "CompositeTypeDef".to_owned());
        assert_is_subtype("Object".to_owned(), "Record".to_owned());
        assert_is_subtype("Object".to_owned(), "TypeDef".to_owned());
        assert_is_subtype("Object".to_owned(), "CompositeTypeDef".to_owned());
        assert_is_subtype("OutputRecord".to_owned(), "TypeDef".to_owned());
        assert_is_subtype("OutputRecord".to_owned(), "Record".to_owned());
        assert_is_subtype("OutputRecord".to_owned(), "OutputTypeDef".to_owned());
        assert_is_subtype("Scalar".to_owned(), "SimpleTypeDef".to_owned());
        assert_is_subtype("Union".to_owned(), "TypeDef".to_owned());
        assert_is_subtype("Union".to_owned(), "CompositeTypeDef".to_owned());
    }

    pub fn viaduct_schema_api_role_hierarchy_is_correct(&self) {
        assert_api_is_subtype("InputTypeDef".to_owned(), "TypeDef".to_owned());
        assert_api_is_subtype("OutputTypeDef".to_owned(), "TypeDef".to_owned());
        assert_api_is_subtype("SimpleTypeDef".to_owned(), "InputTypeDef".to_owned(), "OutputTypeDef".to_owned());
        assert_api_is_subtype("CompositeTypeDef".to_owned(), "OutputTypeDef".to_owned());
    }

    pub fn args_field_of_directive_are_of_the_expected_subtype(&self) {
        assert_is_subtype(return_type("Directive.args".to_owned()).element_type(), "DirectiveArg".to_owned());
    }

    pub fn enum_members_have_the_expected_subtype_of_enum_value(&self) {
        assert_is_subtype(return_type("Enum.values".to_owned()).element_type(), "EnumValue".to_owned());
        assert_is_subtype(return_type("Enum.value".to_owned()), "EnumValue".to_owned(), true);
    }

    pub fn enum_extensions_have_the_expected_subtype_of_extension(&self) -> Inferred { assert_extensions_subtypes("Enum".to_owned(), "EnumValue".to_owned()) }

    pub fn containing_enum_field_of_enum_value_has_expected_enum_type(&self) {
        assert_is_subtype(return_type("EnumValue.containingDef".to_owned()), "Enum".to_owned());
    }

    pub fn enum_value_containing_extension_has_the_expected_subtype_of_extension(&self) {
        assert_containing_extension_subtypes("Enum".to_owned(), "EnumValue".to_owned());
    }

    pub fn containing_def_of_field_is_expected_subtype_of_record(&self) {
        assert_is_subtype(return_type("Field.containingDef".to_owned()), "Record".to_owned());
    }

    pub fn containing_extension_of_field_is_expected_subtype_of_extension(&self) {
        assert_containing_extension_subtypes("Record".to_owned(), "Field".to_owned());
    }

    pub fn args_field_of_field_are_of_the_expected_subtype(&self) {
        assert_is_subtype(return_type("Field.args".to_owned()).element_type(), "FieldArg".to_owned());
    }

    pub fn object_field_narrows_its_owner_and_extension(&self) {
        assert_is_subtype(return_type("ObjectField.containingDef".to_owned()), "Object".to_owned());
        assert_containing_extension_subtypes("Object".to_owned(), "ObjectField".to_owned());
    }

    pub fn containing_def_of_has_default_value_is_expected_subtype_of_def(&self) {
        assert_is_subtype(return_type("HasDefaultValue.containingDef".to_owned()), "Def".to_owned());
    }

    pub fn type_field_of_has_default_value_is_expected_subtype_of_type_expr(&self) {
        assert_is_subtype(return_type("HasDefaultValue.type".to_owned()), "TypeExpr".to_owned());
    }

    pub fn input_extensions_have_the_expected_subtype_of_extension(&self) {
        assert_extensions_subtypes("Input".to_owned(), "Field".to_owned());
    }

    pub fn interface_extensions_have_the_expected_subtype_of_extension(&self) {
        assert_extensions_subtypes("Interface".to_owned(), "Field".to_owned());
    }

    pub fn object_extensions_have_the_expected_subtype_of_extension(&self) {
        assert_extensions_subtypes("Object".to_owned(), "ObjectField".to_owned());
    }

    pub fn object_fields_have_the_expected_subtype(&self) {
        assert_is_subtype(return_type("Object.fields".to_owned()).element_type(), "ObjectField".to_owned());
    }

    pub fn object_field_lookup_has_the_expected_subtype(&self) {
        let field_getter = kclass("Object".to_owned()).members.todo!("translate CallExpression at Kotlin line 321");
        assert_is_subtype(field_getter.return_type, "ObjectField".to_owned(), true);
    }

    pub fn elements_of_recrod_fields_are_of_the_expected_subtype(&self) {
        assert_is_subtype(return_type("Record.fields".to_owned()).element_type(), "Field".to_owned());
    }

    pub fn return_types_of_record_field_functions_are_of_the_expected_subtype(&self) {
        let field_getters = kclass("Record".to_owned()).members.todo!("translate CallExpression at Kotlin line 341");
        assert_eq!(2, field_getters.len(), format!("Expected two field getters ({})", field_getters));
        field_getters.todo!("translate CallExpression at Kotlin line 343");
        assert_is_subtype(return_type("OutputRecord.supers".to_owned()).element_type(), "Interface".to_owned());
        assert_is_subtype(return_type("Object.unions".to_owned()).element_type(), "Union".to_owned());
    }

    pub fn elements_of_output_record_supers_are_of_the_expected_subtype(&self) {
        assert_is_subtype(return_type("OutputRecord.supers".to_owned()).element_type(), "Interface".to_owned());
    }

    pub fn elements_of_object_unions_are_of_the_expected_subtype(&self) {
        assert_is_subtype(return_type("Object.unions".to_owned()).element_type(), "Union".to_owned());
    }

    pub fn as_type_expr_of_type_def_is_expected_subtype(&self) {
        assert_is_subtype(return_type("TypeDef.asTypeExpr".to_owned()), "TypeExpr".to_owned());
    }

    pub fn possible_object_types_of_type_def_is_expected_subtype(&self) {
        assert_is_subtype(return_type("TypeDef.possibleObjectTypes".to_owned()).element_type(), "Object".to_owned());
    }

    pub fn base_type_def_of_type_expr_is_expected_subtype(&self) {
        if self.classes["TypeExpr".to_owned()] == todo!("translate ClassLiteralExpression at Kotlin line 387") { return };
        assert_is_subtype(return_type("TypeExpr.baseTypeDef".to_owned()), "TypeDef".to_owned());
    }

    pub fn union_extensions_have_the_expected_subtype_of_extension(&self) {
        assert_extensions_subtypes("Union".to_owned(), "Object".to_owned());
    }

    pub fn containing_schema_of_directive_returns_schema_implementation_type(&self) {
        assert_is_subtype(return_type("Directive.containingSchema".to_owned()), get_schema_class().star_projected_type);
    }

    pub fn containing_schema_of_type_def_returns_schema_implementation_type(&self) {
        assert_is_subtype(return_type("TypeDef.containingSchema".to_owned()), get_schema_class().star_projected_type);
    }

    pub fn containing_schema_of_scalar_returns_schema_implementation_type(&self) {
        assert_is_subtype(return_type("Scalar.containingSchema".to_owned()), get_schema_class().star_projected_type);
    }

    pub fn containing_schema_of_enum_returns_schema_implementation_type(&self) {
        assert_is_subtype(return_type("Enum.containingSchema".to_owned()), get_schema_class().star_projected_type);
    }

    pub fn containing_schema_of_union_returns_schema_implementation_type(&self) {
        assert_is_subtype(return_type("Union.containingSchema".to_owned()), get_schema_class().star_projected_type);
    }

    pub fn containing_schema_of_interface_returns_schema_implementation_type(&self) {
        assert_is_subtype(return_type("Interface.containingSchema".to_owned()), get_schema_class().star_projected_type);
    }

    pub fn containing_schema_of_object_returns_schema_implementation_type(&self) {
        assert_is_subtype(return_type("Object.containingSchema".to_owned()), get_schema_class().star_projected_type);
    }

    pub fn containing_schema_of_input_returns_schema_implementation_type(&self) {
        assert_is_subtype(return_type("Input.containingSchema".to_owned()), get_schema_class().star_projected_type);
    }

    pub fn return_type(&self, coord: String) -> KType {
        todo!("translate DestructuringDeclaration at Kotlin line 497");
        let kc = if type_name == "SubjectClass".to_owned() { get_schema_class() } else { kclass(type_name) };
        return todo!("translate SafeQualifiedExpression at Kotlin line 499").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 500"));
    }

    pub fn assert_is_subtype(&self, ksubtype: KType, supertype: String, nullable: bool, arguments: Option<Vec<KTypeProjection>>) {
        let ksuperclass = kclass(supertype);
        let ksupertype = todo!("translate WhenExpression at Kotlin line 513");
        assert_is_subtype(ksubtype, ksupertype);
    }

    pub fn assert_is_subtype(&self, subtype: String, supertypes: String) { supertypes.todo!("translate CallExpression at Kotlin line 524") }

    pub fn assert_api_is_subtype(&self, subtype: String, supertypes: String) { supertypes.todo!("translate CallExpression at Kotlin line 532") }

    pub fn assert_extensions_subtypes(&self, container_type: String, member_type: String) {
        if self.skip_extension_tests { return };
        assert_is_subtype(return_type(format!("{}.extensions", container_type)).element_type(), "Extension".to_owned(), vec![KTypeProjection::new(KVariance::invariant, kclass(container_type).star_projected_type), KTypeProjection::new(KVariance::invariant, kclass(member_type).star_projected_type)]);
    }

    pub fn assert_containing_extension_subtypes(&self, container_type: String, member_type: String) {
        if self.skip_extension_tests { return };
        assert_is_subtype(return_type(format!("{}.containingExtension", member_type)), "Extension".to_owned(), vec![KTypeProjection::new(KVariance::invariant, kclass(container_type).star_projected_type), KTypeProjection::new(KVariance::invariant, kclass(member_type).star_projected_type)]);
    }
}

pub struct ViaductSchemaSubtypeContract_Companion {
    pub mandatory_class_names: Inferred,
    pub optional_class_names: Inferred,
}

impl ViaductSchemaSubtypeContract_Companion {
    pub fn new() -> Self {
        Self { mandatory_class_names: vec!["Arg".to_owned(), "FieldArg".to_owned(), "Def".to_owned(), "Directive".to_owned(), "DirectiveArg".to_owned(), "Enum".to_owned(), "EnumValue".to_owned(), "Field".to_owned(), "HasDefaultValue".to_owned(), "Input".to_owned(), "Interface".to_owned(), "Object".to_owned(), "ObjectField".to_owned(), "OutputRecord".to_owned(), "Record".to_owned(), "Scalar".to_owned(), "TopLevelDef".to_owned(), "TypeDef".to_owned(), "Union".to_owned()], optional_class_names: vec!["AppliedDirective".to_owned(), "CompositeTypeDef".to_owned(), "Extension".to_owned(), "ExtensionWithSupers".to_owned(), "InputTypeDef".to_owned(), "OutputTypeDef".to_owned(), "SimpleTypeDef".to_owned(), "TypeExpr".to_owned()] }
    }

    pub fn element_type(&self) -> Inferred { todo!("translate CallExpression at Kotlin line 485") }

    pub fn assert_is_subtype(&self, subtype: KType, supertype: KType) { assert!(subtype.is_subtype_of(supertype), format!("{} is not subtype of {}", subtype, supertype)) }
}
