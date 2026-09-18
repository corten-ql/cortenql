// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/GraphQLSchemaDecoder.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::bit_vector::BitVector;

// Kotlin line 23
pub struct GraphQLSchemaDecoder {
    schema: GraphQLSchema,
    types: HashMap<String, TypeDef>,
    directives: HashMap<String, Directive>,
    union_membership: HashMap<String, Vec<Union>>,
    interface_implementors: HashMap<String, Vec<GraphQLNamedType>>,
}

impl GraphQLSchemaDecoder {
    pub fn new(schema: GraphQLSchema, types: HashMap<String, TypeDef>, directives: HashMap<String, Directive>) -> Self {
        Self { schema, types, directives, union_membership: todo!("derive property at Kotlin line 35"), interface_implementors: todo!("derive property at Kotlin line 46") }
    }

    pub fn decode_type_expr(&self, gtype: GraphQLType) -> TypeExpr<TypeDef> {
        let mut base_type_nullable = true;
        let mut list_nullable = ViaductSchema::type_expr::no_wrappers;
        let mut t = gtype;
        if GraphQLTypeUtil::is_wrapped(t) {
            let wrapper_builder = BitVector::Builder::new();
            todo!("translate DoWhileExpression at Kotlin line 65");
            list_nullable = wrapper_builder.build();
        };
        let base_type_def_name = GraphQLTypeUtil::unwrap_all(gtype)::name;
        let base_type_def = self.types[base_type_def_name].unwrap_or_else(|| error(format!("Type not found: {}", base_type_def_name)));
        return ViaductSchema::TypeExpr::new(base_type_def, base_type_nullable, list_nullable);
    }

    fn decode_type_expr_from_lang(&self, type_: Type<KotlinAny>) -> TypeExpr<TypeDef> { type_.todo!("translate CallExpression at Kotlin line 93") }

    pub fn decode_source_location(&self, def: Option<Node<KotlinAny>>) -> Option<SourceLocation> { todo!("translate SafeQualifiedExpression at Kotlin line 99") }

    pub fn decode_applied_directives(&self, container: GraphQLDirectiveContainer) -> Vec<AppliedDirective<KotlinAny>> { container.applied_directives.todo!("translate CallExpression at Kotlin line 102") }

    fn decode_applied_directive_arg(&self, applied_directive: GraphQLAppliedDirective, arg_def: GraphQLArgument) -> Literal {
        let applied_arg = applied_directive.get_argument(arg_def.name);
        let type_ = decode_type_expr(arg_def.type_);
        let converted_value = todo!("translate WhenExpression at Kotlin line 121");
        return converted_value.unwrap_or_else(|| ViaductSchema::null::todo!("translate CallExpression at Kotlin line 126"));
    }

    fn decode_applied_directives_from_lang(&self, lang_directives: Vec<Directive>) -> Vec<AppliedDirective<KotlinAny>> { lang_directives.todo!("translate CallExpression at Kotlin line 134") }

    pub fn decode_has_default(&self, arg: GraphQLArgument) -> bool { arg.has_set_default_value() }

    pub fn decode_default_value(&self, arg: GraphQLArgument) -> Option<Literal> { if arg.has_set_default_value() {
        ValueConverter::convert(arg.type_, arg.argument_default_value);
    } else {
        None;
    } }

    pub fn compute_unions(&self, object_def: Object) -> Vec<Union> { self.union_membership[object_def.name].unwrap_or_else(|| vec![]) }

    pub fn compute_possible_object_types(&self, interface_def: Interface) -> HashSet<Object> {
        let result = HashSet::new();
        todo!("translate NamedFunction at Kotlin line 158");
        todo!("translate SafeQualifiedExpression at Kotlin line 170");
        return result;
    }

    pub fn create_scalar_extensions(&self, scalar_def: Scalar) -> Vec<Extension<Scalar, !>> {
        let gj_def = scalar_def.gj_def;
        let lang_defs = vec![gj_def.definition] + gj_def.extension_definitions;
        return if lang_defs.todo!("translate CallExpression at Kotlin line 183") || (gj_def.extension_definitions.is_empty() && gj_def.definition == None) {
            vec![ViaductSchema::extension::of(scalar_def, todo!("translate LambdaExpression at Kotlin line 188"), true, decode_applied_directives(gj_def), None)];
        } else {
            let base_directives = todo!("translate SafeQualifiedExpression at Kotlin line 198").unwrap_or_else(|| vec![]);
            let all_directives = decode_applied_directives(gj_def);
            let base_directive_set = base_directives.todo!("translate CallExpression at Kotlin line 201").to_set();
            let extension_directives = all_directives.todo!("translate CallExpression at Kotlin line 202");
            todo!("translate CallExpression at Kotlin line 204");
        };
    }

    pub fn create_enum_extensions(&self, enum_def: Enum) -> Vec<Extension<Enum, EnumValue>> {
        let gj_def = enum_def.gj_def;
        return (vec![gj_def.definition] + gj_def.extension_definitions).todo!("translate CallExpression at Kotlin line 235");
    }

    fn create_enum_value(&self, ev_def: GraphQLEnumValueDefinition, containing_extension: Extension<Enum, EnumValue>, applied_directives: Vec<AppliedDirective<KotlinAny>>) -> Inferred { SchemaWithData::EnumValue::new(containing_extension, ev_def.name, applied_directives, gj_schema_holder(ev_def), ev_def.description) }

    pub fn create_input_extensions(&self, input_def: Input) -> Vec<Extension<Input, Field>> {
        let gj_def = input_def.gj_def;
        return (vec![gj_def.definition] + gj_def.extension_definitions).todo!("translate CallExpression at Kotlin line 276");
    }

    fn create_input_field(&self, field_def: GraphQLInputObjectField, containing_extension: Extension<Input, Field>, applied_directives: Vec<AppliedDirective<KotlinAny>>) -> Field {
        let has_default = field_def.has_set_default_value();
        let default_value = if has_default {
            ValueConverter::convert(field_def.type_, field_def.input_field_default_value);
        } else {
            None;
        };
        todo!("translate AnnotatedExpression at Kotlin line 318");
    }

    pub fn create_interface_extensions(&self, interface_def: Interface) -> Vec<ExtensionWithSupers<Interface, Field>> {
        let gj_def = interface_def.gj_def;
        return (vec![gj_def.definition] + gj_def.extension_definitions).todo!("translate CallExpression at Kotlin line 335");
    }

    pub fn create_object_extensions(&self, object_def: Object) -> Vec<ExtensionWithSupers<Object, ObjectField>> {
        let gj_def = object_def.gj_def;
        return (vec![gj_def.definition] + gj_def.extension_definitions).todo!("translate CallExpression at Kotlin line 385");
    }

    pub fn create_union_extensions(&self, union_def: Union) -> Vec<Extension<Union, Object>> {
        let gj_def = union_def.gj_def;
        return (vec![gj_def.definition] + gj_def.extension_definitions).todo!("translate CallExpression at Kotlin line 433");
    }

    pub fn populate(&self, directive: Directive) {
        let gj_def = directive.gj_def;
        let is_repeatable = gj_def.is_repeatable;
        let allowed_locations = gj_def.valid_locations().todo!("translate CallExpression at Kotlin line 462").to_set();
        let source_location = todo!("translate SafeQualifiedExpression at Kotlin line 464");
        let args = gj_def.arguments.todo!("translate CallExpression at Kotlin line 467");
        directive.populate(is_repeatable, allowed_locations, source_location, args, gj_def.description);
    }

    fn create_output_field(&self, field_def: GraphQLFieldDefinition, containing_extension: Extension<Record, Field>, applied_directives: Vec<AppliedDirective<KotlinAny>>) -> Field {
        return SchemaWithData::Field::new(containing_extension, field_def.name, decode_type_expr(field_def.type_), applied_directives, false, None, gj_schema_holder(field_def), field_def.description, todo!("translate LambdaExpression at Kotlin line 498"));
    }

    fn create_object_field(&self, field_def: GraphQLFieldDefinition, containing_extension: ExtensionWithSupers<Object, ObjectField>, applied_directives: Vec<AppliedDirective<KotlinAny>>) -> ObjectField { SchemaWithData::ObjectField::new(containing_extension, field_def.name, decode_type_expr(field_def.type_), applied_directives, false, None, gj_schema_holder(field_def), field_def.description, todo!("translate LambdaExpression at Kotlin line 516")) }

    fn create_field_args(&self, field: Field, field_def: GraphQLFieldDefinition) -> Vec<FieldArg> { field_def.arguments.todo!("translate CallExpression at Kotlin line 523") }
}
