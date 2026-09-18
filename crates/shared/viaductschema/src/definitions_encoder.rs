// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/DefinitionsEncoder.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 5
pub fn encode_definitions(receiver: SchemaEncoder) {
    out.write_int(MAGIC_DEFINITIONS);
    let sorted_directives = topological_sort_directives(schema_info.input_schema.directives.values);
    todo!("translate ForExpression at Kotlin line 12");
    todo!("translate ForExpression at Kotlin line 17");
}

// Kotlin line 22
fn encode_directive(receiver: SchemaEncoder, directive: Directive) {
    out.write_int(schema_info.identifier_index(directive.name));
    out.write_int(schema_info.description_index(directive.description));
    let source_name = todo!("translate SafeQualifiedExpression at Kotlin line 30");
    let ref_plus = DefinitionRefPlus::new(schema_info.source_name_index(source_name));
    out.write_int(ref_plus.word);
    let directive_info = DirectiveInfo::new(directive);
    out.write_int(directive_info.word);
    if directive_info.has_args() {
        encode_args(directive.args);
    };
}

// Kotlin line 46
fn encode_type_def(receiver: SchemaEncoder, td: TypeDef) {
    out.write_int(schema_info.identifier_index(td.name));
    out.write_int(schema_info.description_index(td.description));
    todo!("translate WhenExpression at Kotlin line 53");
}

// Kotlin line 114
fn encode_extension_list<E>(receiver: SchemaEncoder, extensions: Vec<E>, has_implemented_types: Box<dyn Fn(E) -> bool>, encode_members: Box<dyn Fn(E) -> ()>) {
    extensions.todo!("translate CallExpression at Kotlin line 124");
}

// Kotlin line 140
fn encode_list_or_marker<T>(receiver: SchemaEncoder, items: Vec<T>, encode: Box<dyn Fn(Vec<T>) -> ()>) {
    if items.is_not_empty {
        encode(items);
    } else {
        out.write_int(EMPTY_LIST_MARKER);
    };
}

// Kotlin line 155
fn encode_applied_directives(receiver: SchemaEncoder, applied_directives: Vec<AppliedDirective<KotlinAny>>) {
    applied_directives.todo!("translate CallExpression at Kotlin line 161");
}

// Kotlin line 180
fn filter_applied_directive_arguments(receiver: SchemaEncoder, applied_directive: AppliedDirective<KotlinAny>) -> Vec<(String, Literal)> {
    let directive_def = todo!("translate CallExpression at Kotlin line 187");
    return applied_directive.arguments.entries.todo!("translate CallExpression at Kotlin line 192").todo!("translate CallExpression at Kotlin line 198").todo!("translate CallExpression at Kotlin line 199");
}

// Kotlin line 202
fn can_omit_argument(arg_def: HasDefaultValue, arg_value: Literal) -> bool {
    return todo!("translate WhenExpression at Kotlin line 209");
}

// Kotlin line 220
fn default_value_repr(receiver: HasDefaultValue) -> Option<KotlinAny> {
    if !has_default { return None };
    return ValueStringConverter::value_to_string(default_value);
}

// Kotlin line 230
fn values_equal(a: Option<KotlinAny>, b: Option<KotlinAny>) -> bool {
    if a == None && b == None { return true };
    if a == None || b == None { return false };
    return a == b;
}

// Kotlin line 244
fn encode_applied_directive_arguments(receiver: SchemaEncoder, applied_directive: AppliedDirective<KotlinAny>, args_to_encode: Vec<(String, Literal)>) {
    let directive_def = schema_info.input_schema.directives[applied_directive.name].unwrap_or_else(|| todo!("map exception to Result at Kotlin line 249"));
    args_to_encode.todo!("translate CallExpression at Kotlin line 250");
}

// Kotlin line 264
fn encode_type_defs(receiver: SchemaEncoder, type_defs: Vec<TypeDef>) {
    type_defs.todo!("translate CallExpression at Kotlin line 265");
}

// Kotlin line 270
fn encode_type_defs_or_marker(receiver: SchemaEncoder, type_defs: Vec<TypeDef>) {
    todo!("translate CallExpression at Kotlin line 271");
}

// Kotlin line 274
fn encode_input_like_field(receiver: SchemaEncoder, name: String, type_: TypeExpr<KotlinAny>, has_default: bool, default_value: Option<KotlinAny>, has_next: bool, applied_directives: Vec<AppliedDirective<KotlinAny>>, description: Option<String>) {
    let has_applied_dirs = applied_directives.is_not_empty();
    let ref_plus = InputLikeFieldRefPlus::new(schema_info.identifier_index(name), has_default, has_applied_dirs, has_next);
    out.write_int(ref_plus.word);
    out.write_int(schema_info.description_index(description));
    if has_applied_dirs {
        encode_applied_directives(applied_directives);
    };
    out.write_int(todo!("translate PostfixExpression at Kotlin line 299"));
    if has_default {
        out.write_int(constants_encoder.find_ref(default_value));
    };
}

// Kotlin line 305
fn encode_args(receiver: SchemaEncoder, args: Vec<Arg>) {
    args.todo!("translate CallExpression at Kotlin line 309");
}

// Kotlin line 322
fn encode_input_fields(receiver: SchemaEncoder, fields: Vec<Field>) {
    fields.todo!("translate CallExpression at Kotlin line 327");
}

// Kotlin line 332
fn encode_input_fields_or_marker(receiver: SchemaEncoder, fields: Vec<Field>) {
    todo!("translate CallExpression at Kotlin line 333");
}

// Kotlin line 336
fn encode_enum_values_or_marker(receiver: SchemaEncoder, values: Vec<EnumValue>) {
    todo!("translate CallExpression at Kotlin line 337");
}

// Kotlin line 354
fn encode_fields(receiver: SchemaEncoder, fields: Vec<Field>) {
    fields.todo!("translate CallExpression at Kotlin line 359");
}

// Kotlin line 380
fn encode_fields_or_marker(receiver: SchemaEncoder, fields: Vec<Field>) {
    todo!("translate CallExpression at Kotlin line 381");
}

// Kotlin line 384
fn tag_if(receiver: i32, needs_tag: bool) -> Inferred { todo!("translate BinaryExpression at Kotlin line 385") }

// Kotlin line 387
pub fn is_not_empty() -> Inferred { todo!("property initialization at Kotlin line 387") }

// Kotlin line 389
fn encode<T>(receiver: Vec<T>, encoder: Box<dyn Fn(T, bool) -> ()>) {
    let i = self.iterator();
    let mut has_next = i.has_next();
    todo!("translate WhileExpression at Kotlin line 392");
}

// Kotlin line 403
pub fn topological_sort_directives(directives: Vec<Directive>) -> Vec<Directive> {
    if directives.is_empty() { return vec![] };
    let by_name = directives.todo!("translate CallExpression at Kotlin line 417");
    let white = directives.todo!("translate CallExpression at Kotlin line 420").to_mutable_set();
    let gray = HashSet::new();
    let black = HashSet::new();
    todo!("translate NamedFunction at Kotlin line 424");
    let path = vec![];
    return todo!("translate CallExpression at Kotlin line 441");
}
