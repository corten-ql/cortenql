// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/TypeDefinitionRegistryDecoder.kt
use std::collections::{HashMap, HashSet};
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 13
pub struct TypeDefinitionRegistryDecoder {
    registry: TypeDefinitionRegistry,
    types: HashMap<String, TypeDef>,
    directives: HashMap<String, Directive>,
}

impl TypeDefinitionRegistryDecoder {
    pub fn new(registry: TypeDefinitionRegistry, types: HashMap<String, TypeDef>, directives: HashMap<String, Directive>) -> Self {
        Self { registry, types, directives }
    }

    pub fn decode_type_expr(&self, type_: Type<KotlinAny>) -> TypeExpr<TypeDef> { type_.todo!("translate CallExpression at Kotlin line 26") }

    pub fn decode_source_location(&self, node: Option<Node<KotlinAny>>) -> Option<SourceLocation> { todo!("translate SafeQualifiedExpression at Kotlin line 34") }

    pub fn decode_applied_directives(&self, lang_directives: Vec<Directive>) -> Vec<AppliedDirective<KotlinAny>> { lang_directives.todo!("translate CallExpression at Kotlin line 36") }

    fn decode_applied_directive(&self, dir: Directive) -> AppliedDirective<KotlinAny> {
        let def = self.registry.get_directive_definition(dir.name).or_else(None).unwrap_or_else(|| error(todo!("translate StringTemplateExpression at Kotlin line 40")));
        let directive_def = self.directives[dir.name].unwrap_or_else(|| error(todo!("translate StringTemplateExpression at Kotlin line 42")));
        return dir.todo!("translate CallExpression at Kotlin line 43");
    }

    pub fn decode_has_default(&self, ivd: InputValueDefinition) -> bool { ivd.default_value != None }

    pub fn decode_default_value(&self, ivd: InputValueDefinition) -> Option<Literal> { if ivd.default_value != None {
        ValueConverter::convert(decode_type_expr(ivd.type_), ivd.default_value);
    } else {
        None;
    } }

    pub fn create_scalar_extensions(&self, scalar_def: Scalar) -> Vec<Extension<Scalar, !>> {
        return (vec![scalar_def.gjr_def] + scalar_def.gjr_extension_defs).todo!("translate CallExpression at Kotlin line 58");
    }

    pub fn create_enum_extensions(&self, enum_def: Enum) -> Vec<Extension<Enum, EnumValue>> {
        return (vec![enum_def.gjr_def] + enum_def.gjr_extension_defs).todo!("translate CallExpression at Kotlin line 72");
    }

    pub fn create_input_extensions(&self, input_def: Input) -> Vec<Extension<Input, Field>> {
        return (vec![input_def.gjr_def] + input_def.gjr_extension_defs).todo!("translate CallExpression at Kotlin line 96");
    }

    pub fn create_interface_extensions(&self, interface_def: Interface) -> Vec<ExtensionWithSupers<Interface, Field>> {
        return (vec![interface_def.gjr_def] + interface_def.gjr_extension_defs).todo!("translate CallExpression at Kotlin line 123");
    }

    pub fn create_object_extensions(&self, object_def: Object) -> Vec<ExtensionWithSupers<Object, ObjectField>> {
        return (vec![object_def.gjr_def] + object_def.gjr_extension_defs).todo!("translate CallExpression at Kotlin line 148");
    }

    pub fn create_union_extensions(&self, union_def: Union) -> Vec<Extension<Union, Object>> {
        return (vec![union_def.gjr_def] + union_def.gjr_extension_defs).todo!("translate CallExpression at Kotlin line 172");
    }

    pub fn populate(&self, directive: Directive) {
        let def = directive.gjr_def;
        let is_repeatable = def.is_repeatable;
        let allowed_locations = def.directive_locations.todo!("translate CallExpression at Kotlin line 193").to_set();
        let source_location = decode_source_location(def);
        let args = def.input_value_definitions.todo!("translate CallExpression at Kotlin line 196");
        directive.populate(is_repeatable, allowed_locations, source_location, args, todo!("translate SafeQualifiedExpression at Kotlin line 214"));
    }

    fn create_output_field(&self, field_def: FieldDefinition, containing_extension: Extension<Record, Field>) -> Field {
        return SchemaWithData::Field::new(containing_extension, field_def.name, decode_type_expr(field_def.type_), decode_applied_directives(field_def.directives), false, None, gj_schema_raw_holder(field_def), todo!("translate SafeQualifiedExpression at Kotlin line 231"), todo!("translate LambdaExpression at Kotlin line 232"));
    }

    fn create_object_field(&self, field_def: FieldDefinition, containing_extension: ExtensionWithSupers<Object, ObjectField>) -> ObjectField { SchemaWithData::ObjectField::new(containing_extension, field_def.name, decode_type_expr(field_def.type_), decode_applied_directives(field_def.directives), false, None, gj_schema_raw_holder(field_def), todo!("translate SafeQualifiedExpression at Kotlin line 248"), todo!("translate LambdaExpression at Kotlin line 249")) }

    fn create_field_args(&self, field: Field, field_def: FieldDefinition) -> Vec<FieldArg> { field_def.input_value_definitions.todo!("translate CallExpression at Kotlin line 256") }
}
