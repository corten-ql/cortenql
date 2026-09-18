// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/FilteredSchema.kt
use std::collections::{HashMap, HashSet};
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 5
pub fn filtered_schema<T>(filter: SchemaFilter, schema_entries: Vec<Entry<String, T>>, directive_entries: Vec<Entry<String, Directive>>, schema_invariant_options: SchemaInvariantOptions, query_type_name_from_base_schema: Option<String>, mutation_type_name_from_base_schema: Option<String>, subscription_type_name_from_base_schema: Option<String>) -> SchemaWithData {
    let schema = SchemaWithData::new();
    let defs = todo!("translate CallExpression at Kotlin line 35");
    let directives = directive_entries.todo!("translate CallExpression at Kotlin line 54").todo!("translate CallExpression at Kotlin line 55");
    let decoder = FilteredSchemaDecoder::new(filter, defs, directives);
    todo!("translate ForExpression at Kotlin line 62");
    todo!("translate ForExpression at Kotlin line 101");
    todo!("translate NamedFunction at Kotlin line 105");
    schema.populate(directives, defs, root_def(query_type_name_from_base_schema), root_def(mutation_type_name_from_base_schema), root_def(subscription_type_name_from_base_schema));
    let violations = FailureCollector::new();
    check_viaduct_schema_invariants(schema, violations, schema_invariant_options);
    violations.assert_empty_multiline("FilteredSchema failed the following invariant checks:\n".to_owned());
    return schema;
}

// Kotlin line 130
pub struct FilteredSchemaDecoder {
    filter: SchemaFilter,
    filtered_types: HashMap<String, TypeDef>,
    filtered_directives: HashMap<String, Directive>,
}

impl FilteredSchemaDecoder {
    pub fn new(filter: SchemaFilter, filtered_types: HashMap<String, TypeDef>, filtered_directives: HashMap<String, Directive>) -> Self {
        Self { filter, filtered_types, filtered_directives }
    }

    pub fn get_filtered_type(&self, name: String) -> Option<TypeDef> { self.filtered_types[name] }

    fn remap_applied_directives(&self, unfiltered_applied_directives: Vec<AppliedDirective<KotlinAny>>) -> Vec<AppliedDirective<KotlinAny>> { unfiltered_applied_directives.todo!("translate CallExpression at Kotlin line 147") }

    pub fn create_scalar_extensions(&self, scalar: Scalar) -> Vec<Extension<Scalar, !>> {
        let unfiltered_def = scalar.unfiltered_def;
        return unfiltered_def.extensions.todo!("translate CallExpression at Kotlin line 157");
    }

    pub fn create_enum_extensions(&self, enum_def: Enum) -> Vec<Extension<Enum, EnumValue>> {
        let unfiltered_def = enum_def.unfiltered_def;
        return unfiltered_def.extensions.todo!("translate CallExpression at Kotlin line 172");
    }

    pub fn create_input_extensions(&self, input_def: Input) -> Vec<Extension<Input, Field>> {
        let unfiltered_def = input_def.unfiltered_def;
        return unfiltered_def.extensions.todo!("translate CallExpression at Kotlin line 199");
    }

    pub fn create_union_extensions(&self, union_def: Union) -> Vec<Extension<Union, Object>> {
        let unfiltered_def = union_def.unfiltered_def;
        return unfiltered_def.extensions.todo!("translate CallExpression at Kotlin line 218");
    }

    pub fn create_interface_extensions(&self, interface_def: Interface, filtered_supers: Vec<Interface>) -> Vec<ExtensionWithSupers<Interface, Field>> {
        let unfiltered_def = interface_def.unfiltered_def;
        let super_names = filtered_supers.todo!("translate CallExpression at Kotlin line 240").to_set();
        return unfiltered_def.extensions.todo!("translate CallExpression at Kotlin line 241");
    }

    pub fn compute_filtered_supers(&self, unfiltered_def: OutputRecord) -> Vec<Interface> { unfiltered_def.supers.todo!("translate CallExpression at Kotlin line 262").todo!("translate CallExpression at Kotlin line 263") }

    pub fn compute_possible_object_types(&self, interface_def: Interface) -> HashSet<Object> {
        let unfiltered_def = interface_def.unfiltered_def;
        return unfiltered_def.possible_object_types.todo!("translate CallExpression at Kotlin line 268").todo!("translate CallExpression at Kotlin line 269").to_set();
    }

    fn include_possible_sub_type(&self, possible_sub_type: OutputRecord, target_super_type: Interface) -> bool { todo!("translate WhenExpression at Kotlin line 277") }

    pub fn create_object_extensions(&self, object_def: Object, filtered_supers: Vec<Interface>) -> Vec<ExtensionWithSupers<Object, ObjectField>> {
        let unfiltered_def = object_def.unfiltered_def;
        let super_names = filtered_supers.todo!("translate CallExpression at Kotlin line 292").to_set();
        return unfiltered_def.extensions.todo!("translate CallExpression at Kotlin line 293");
    }

    pub fn compute_filtered_unions(&self, object_def: Object) -> Vec<Union> {
        let unfiltered_def = object_def.unfiltered_def;
        return unfiltered_def.unions.todo!("translate CallExpression at Kotlin line 315").todo!("translate CallExpression at Kotlin line 316");
    }

    pub fn populate(&self, directive: Directive) {
        let unfiltered_def = directive.unfiltered_def;
        let args = unfiltered_def.args.todo!("translate CallExpression at Kotlin line 323");
        directive.populate(unfiltered_def.is_repeatable, unfiltered_def.allowed_locations, unfiltered_def.source_location, args, unfiltered_def.description);
    }

    fn create_field(&self, unfiltered_field: Field, containing_extension: Extension<Record, Field>) -> Field {
        let type_expr = create_type_expr_from_defs(unfiltered_field.type_);
        return SchemaWithData::Field::new(containing_extension, unfiltered_field.name, type_expr, remap_applied_directives(unfiltered_field.applied_directives), unfiltered_field.has_default, if unfiltered_field.has_default { unfiltered_field.default_value } else { None }, filtered_schema_holder(unfiltered_field), unfiltered_field.description, todo!("translate LambdaExpression at Kotlin line 349"));
    }

    fn create_object_field(&self, unfiltered_field: ObjectField, containing_extension: ExtensionWithSupers<Object, ObjectField>) -> ObjectField {
        let type_expr = create_type_expr_from_defs(unfiltered_field.type_);
        return SchemaWithData::ObjectField::new(containing_extension, unfiltered_field.name, type_expr, remap_applied_directives(unfiltered_field.applied_directives), unfiltered_field.has_default, if unfiltered_field.has_default { unfiltered_field.default_value } else { None }, filtered_schema_holder(unfiltered_field), unfiltered_field.description, todo!("translate LambdaExpression at Kotlin line 367"));
    }

    fn create_field_args(&self, field: Field, unfiltered_field: Field) -> Vec<FieldArg> { unfiltered_field.args.todo!("translate CallExpression at Kotlin line 376").todo!("translate CallExpression at Kotlin line 377") }

    fn create_directive_arg(&self, unfiltered_arg: DirectiveArg, directive: Directive) -> DirectiveArg {
        let type_expr = create_type_expr_from_defs(unfiltered_arg.type_);
        return SchemaWithData::DirectiveArg::new(directive, unfiltered_arg.name, type_expr, remap_applied_directives(unfiltered_arg.applied_directives), unfiltered_arg.has_default, if unfiltered_arg.has_default { unfiltered_arg.default_value } else { None }, filtered_schema_holder(unfiltered_arg), unfiltered_arg.description);
    }

    fn create_type_expr_from_defs(&self, unfiltered_type_expr: TypeExpr<KotlinAny>) -> TypeExpr<TypeDef> {
        let base_type_def = self.filtered_types[unfiltered_type_expr.base_type_def.name].unwrap_or_else(|| error(todo!("translate StringTemplateExpression at Kotlin line 410")));
        return ViaductSchema::TypeExpr::new(base_type_def, unfiltered_type_expr.base_type_nullable, unfiltered_type_expr.list_nullable);
    }
}

// Kotlin line 415
pub trait SchemaFilter {
    fn include_type_def(&self, type_def: TypeDef) -> bool;
    fn include_field(&self, field: Field) -> bool;
    fn include_directive(&self, directive: Directive) -> bool { true }
    fn include_field_arg(&self, arg: FieldArg) -> bool { true }
    fn include_enum_value(&self, enum_value: EnumValue) -> bool;
    fn include_super(&self, record: OutputRecord, super_interface: Interface) -> bool;
}
