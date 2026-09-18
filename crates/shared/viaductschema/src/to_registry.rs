// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/graphqljava/extensions/ToRegistry.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;
use crate::value_converter::to_graph_ql_java_value;

// Kotlin line 32
#[derive(Debug, Clone, PartialEq)]
pub struct TypeDefinitionRegistryOptions {
    pub add_stubs_on_empty_types: bool,
    pub retain_extensions_without_members: bool,
}

impl TypeDefinitionRegistryOptions {
    pub fn new(add_stubs_on_empty_types: bool, retain_extensions_without_members: bool) -> Self {
        Self { add_stubs_on_empty_types, retain_extensions_without_members }
    }
}

pub struct TypeDefinitionRegistryOptions_Companion {
    pub default: Inferred,
    pub no_stubs: Inferred,
    pub runtime: Inferred,
}

impl TypeDefinitionRegistryOptions_Companion {
    pub fn new() -> Self {
        Self { default: TypeDefinitionRegistryOptions::new(true), no_stubs: TypeDefinitionRegistryOptions::new(false), runtime: TypeDefinitionRegistryOptions::new(false, true) }
    }
}

// Kotlin line 49
pub fn to_registry(receiver: ViaductSchema, options: TypeDefinitionRegistryOptions) -> TypeDefinitionRegistry {
    let result = TypeDefinitionRegistry::new();
    self.types.entries.todo!("translate CallExpression at Kotlin line 52");
    if options.add_stubs_on_empty_types {
        result.add(get_viaduct_ignore_symbol_as_object_type_definition());
    };
    self.directives.todo!("translate CallExpression at Kotlin line 88");
    return result;
}

// Kotlin line 92
pub fn to_registry_without_extension_type_definitions(receiver: ViaductSchema, options: TypeDefinitionRegistryOptions) -> TypeDefinitionRegistry {
    let result = TypeDefinitionRegistry::new();
    self.types.entries.todo!("translate CallExpression at Kotlin line 95");
    if options.add_stubs_on_empty_types {
        result.add(get_viaduct_ignore_symbol_as_object_type_definition());
    };
    self.directives.todo!("translate CallExpression at Kotlin line 125");
    return result;
}

// Kotlin line 129
pub fn to_directive_definition(receiver: Directive) -> Inferred { DirectiveDefinition::new_directive_definition()::name(name)::description(to_description())::input_value_definitions(args.todo!("translate CallExpression at Kotlin line 134"))::repeatable(is_repeatable)::directive_locations(allowed_locations.todo!("translate CallExpression at Kotlin line 136"))::build() }

// Kotlin line 139
pub fn scalar_type_definition(receiver: Scalar) -> Inferred { ScalarTypeDefinition::new_scalar_type_definition()::name(self.name)::description(to_description())::directives(applied_directives.todo!("translate CallExpression at Kotlin line 144"))::source_location(todo!("translate SafeQualifiedExpression at Kotlin line 145"))::build() }

// Kotlin line 148
pub fn to_merged_object_type_definition(receiver: Object, options: TypeDefinitionRegistryOptions) -> ObjectTypeDefinition {
    let all_fields = extensions.todo!("translate CallExpression at Kotlin line 149");
    let all_field_defs = all_fields.todo!("translate CallExpression at Kotlin line 153") + if options.add_stubs_on_empty_types {
        get_viaduct_ignore_symbol_as_field_definition_list();
    } else {
        vec![];
    };
    return ObjectTypeDefinition::new_object_type_definition()::name(extensions.first().def.name)::description(to_description())::field_definitions(all_field_defs)::directives(extensions.todo!("translate CallExpression at Kotlin line 165").flatten().todo!("translate CallExpression at Kotlin line 165"))::implementz(extensions.todo!("translate CallExpression at Kotlin line 166").todo!("translate CallExpression at Kotlin line 166"))::build();
}

// Kotlin line 170
fn get_viaduct_ignore_symbol_as_field_definition_list() -> Vec<FieldDefinition> { vec![FieldDefinition::new_field_definition()::name(ViaductSchema::viaduct_ignore_symbol)::type_(TypeName::new("String".to_owned()))::build()] }

// Kotlin line 182
fn get_viaduct_ignore_symbol_as_object_type_definition() -> ObjectTypeDefinition { ObjectTypeDefinition::new_object_type_definition()::name(ViaductSchema::viaduct_ignore_symbol)::field_definitions(get_viaduct_ignore_symbol_as_field_definition_list())::build() }

// Kotlin line 192
fn to_description(receiver: Def) -> Option<Description> { todo!("translate SafeQualifiedExpression at Kotlin line 192") }

// Kotlin line 194
fn to_source_location_definition(receiver: SourceLocation) -> Inferred { graphql.language.SourceLocation::new(-1, -1, self.source_name) }

// Kotlin line 196
pub fn to_object_type_definition(receiver: Object, options: TypeDefinitionRegistryOptions) -> Inferred { ObjectTypeDefinition::new_object_type_definition()::name(extensions.first().def.name)::description(to_description())::field_definitions(extensions.first().members.todo!("translate CallExpression at Kotlin line 202") + if options.add_stubs_on_empty_types { get_viaduct_ignore_symbol_as_field_definition_list() } else { vec![] })::directives(extensions.first().applied_directives.todo!("translate CallExpression at Kotlin line 204"))::source_location(todo!("translate SafeQualifiedExpression at Kotlin line 205"))::implementz(extensions.first().supers.todo!("translate CallExpression at Kotlin line 206"))::build() }

// Kotlin line 209
pub fn to_object_type_definition_extensions(receiver: Object) -> Inferred { extensions.drop(1).todo!("translate CallExpression at Kotlin line 210") }

// Kotlin line 224
pub fn to_field_definition(receiver: Field) -> FieldDefinition { FieldDefinition::new_field_definition()::name(name)::description(to_description())::type_(type_.to_type_for_type_definition())::input_value_definitions(args.todo!("translate CallExpression at Kotlin line 230"))::directives(applied_directives.todo!("translate CallExpression at Kotlin line 231"))::build() }

// Kotlin line 234
pub fn to_merged_input_type_definition(receiver: Input) -> InputObjectTypeDefinition {
    let all_fields = extensions.todo!("translate CallExpression at Kotlin line 235");
    return InputObjectTypeDefinition::new_input_object_definition()::name(all_fields.first().containing_def.name)::description(to_description())::input_value_definitions(all_fields.todo!("translate CallExpression at Kotlin line 240"))::directives(extensions.todo!("translate CallExpression at Kotlin line 241").flatten().todo!("translate CallExpression at Kotlin line 241"))::source_location(todo!("translate SafeQualifiedExpression at Kotlin line 242"))::build();
}

// Kotlin line 246
pub fn to_input_object_type_definition(receiver: Input) -> Inferred { InputObjectTypeDefinition::new_input_object_definition()::name(extensions.first().def.name)::description(to_description())::input_value_definitions(extensions.first().members.todo!("translate CallExpression at Kotlin line 251"))::directives(extensions.first().applied_directives.todo!("translate CallExpression at Kotlin line 252"))::source_location(todo!("translate SafeQualifiedExpression at Kotlin line 253"))::build() }

// Kotlin line 256
pub fn to_input_object_type_definition_extensions(receiver: Input) -> Inferred { extensions.drop(1).todo!("translate CallExpression at Kotlin line 257") }

// Kotlin line 267
pub fn to_merged_interface_type_definition(receiver: Interface, options: TypeDefinitionRegistryOptions) -> InterfaceTypeDefinition {
    let all_fields = extensions.todo!("translate CallExpression at Kotlin line 268");
    let all_field_defs = all_fields.todo!("translate CallExpression at Kotlin line 272") + if options.add_stubs_on_empty_types {
        get_viaduct_ignore_symbol_as_field_definition_list();
    } else {
        vec![];
    };
    return InterfaceTypeDefinition::new_interface_type_definition()::name(extensions.first().def.name)::description(to_description())::definitions(all_field_defs)::directives(extensions.todo!("translate CallExpression at Kotlin line 283").flatten().todo!("translate CallExpression at Kotlin line 283"))::source_location(todo!("translate SafeQualifiedExpression at Kotlin line 284"))::implementz(extensions.todo!("translate CallExpression at Kotlin line 285"))::build();
}

// Kotlin line 289
pub fn to_interface_type_definition(receiver: Interface, options: TypeDefinitionRegistryOptions) -> Inferred { InterfaceTypeDefinition::new_interface_type_definition()::name(extensions.first().def.name)::description(to_description())::definitions(extensions.first().members.todo!("translate CallExpression at Kotlin line 295") + if options.add_stubs_on_empty_types { get_viaduct_ignore_symbol_as_field_definition_list() } else { vec![] })::directives(extensions.first().applied_directives.todo!("translate CallExpression at Kotlin line 297"))::source_location(todo!("translate SafeQualifiedExpression at Kotlin line 298"))::implementz(extensions.first().supers.todo!("translate CallExpression at Kotlin line 299"))::build() }

// Kotlin line 302
pub fn to_interface_type_definition_extensions(receiver: Interface) -> Inferred { extensions.drop(1).todo!("translate CallExpression at Kotlin line 303") }

// Kotlin line 317
pub fn input_value_definition(receiver: HasDefaultValue) -> Inferred { InputValueDefinition::new_input_value_definition()::name(name)::description(to_description())::type_(type_.to_type_for_type_definition())::default_value(if has_default { effective_default_value.to_graph_ql_java_value() } else { None })::directives(applied_directives.todo!("translate CallExpression at Kotlin line 324"))::build() }

// Kotlin line 327
pub fn to_directive_for_type_definition(receiver: AppliedDirective<KotlinAny>) -> Inferred { Directive::new_directive()::name(name)::arguments(arguments.entries.todo!("translate CallExpression at Kotlin line 334").todo!("translate CallExpression at Kotlin line 335"))::build() }

// Kotlin line 344
pub fn to_merged_union_type_definition(receiver: Union, options: TypeDefinitionRegistryOptions) -> UnionTypeDefinition {
    let all_members = extensions.todo!("translate CallExpression at Kotlin line 345");
    let all_member_defs = all_members.todo!("translate CallExpression at Kotlin line 350") + if options.add_stubs_on_empty_types {
        vec![TypeName::new(ViaductSchema::viaduct_ignore_symbol)];
    } else {
        vec![];
    };
    return UnionTypeDefinition::new_union_type_definition()::name(extensions.first().def.name)::description(to_description())::member_types(all_member_defs)::source_location(todo!("translate SafeQualifiedExpression at Kotlin line 361"))::directives(extensions.todo!("translate CallExpression at Kotlin line 362").flatten().todo!("translate CallExpression at Kotlin line 362"))::build();
}

// Kotlin line 366
pub fn union_type_definition(receiver: Union, options: TypeDefinitionRegistryOptions) -> Inferred { UnionTypeDefinition::new_union_type_definition()::name(extensions.first().def.name)::description(to_description())::member_types(extensions.first().members.todo!("translate CallExpression at Kotlin line 372") + if options.add_stubs_on_empty_types { vec![TypeName::new(ViaductSchema::viaduct_ignore_symbol)] } else { vec![] })::directives(extensions.first().applied_directives.todo!("translate CallExpression at Kotlin line 374"))::source_location(todo!("translate SafeQualifiedExpression at Kotlin line 375"))::build() }

// Kotlin line 378
pub fn union_type_definition_extensions(receiver: Union) -> Inferred { extensions.drop(1).todo!("translate CallExpression at Kotlin line 379") }

// Kotlin line 394
pub fn to_merged_enum_type_definition(receiver: Enum) -> EnumTypeDefinition {
    let all_members = extensions.todo!("translate CallExpression at Kotlin line 395");
    return EnumTypeDefinition::new_enum_type_definition()::name(extensions.first().def.name)::description(to_description())::enum_value_definitions(all_members.todo!("translate CallExpression at Kotlin line 401"))::directives(extensions.todo!("translate CallExpression at Kotlin line 409").flatten().todo!("translate CallExpression at Kotlin line 409"))::source_location(todo!("translate SafeQualifiedExpression at Kotlin line 410"))::build();
}

// Kotlin line 414
pub fn enum_type_definition(receiver: Enum) -> Inferred { EnumTypeDefinition::new_enum_type_definition()::name(extensions.first().def.name)::description(to_description())::enum_value_definitions(extensions.first().members.todo!("translate CallExpression at Kotlin line 420"))::directives(extensions.first().applied_directives.todo!("translate CallExpression at Kotlin line 428"))::source_location(todo!("translate SafeQualifiedExpression at Kotlin line 429"))::build() }

// Kotlin line 432
pub fn enum_type_definition_extensions(receiver: Enum) -> Inferred { extensions.drop(1).todo!("translate CallExpression at Kotlin line 433") }

// Kotlin line 451
fn construct_nested_list_type(receiver: TypeExpr<KotlinAny>, base_type: Type<KotlinAny>, list_depth: i32) -> Type<KotlinAny> { (todo!("translate BinaryExpression at Kotlin line 455")).todo!("translate CallExpression at Kotlin line 455") }

// Kotlin line 460
pub fn to_type_for_type_definition(receiver: TypeExpr<KotlinAny>) -> Type<KotlinAny> {
    let type_name = TypeName::new(base_type_def.name);
    let base_type = if !base_type_nullable { NonNullType::new(type_name) } else { type_name };
    return if is_list {
        self.construct_nested_list_type(base_type, list_depth);
    } else {
        base_type;
    };
}
