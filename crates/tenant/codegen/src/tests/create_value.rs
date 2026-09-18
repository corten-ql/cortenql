// Draft only. Source core/tenant/codegen/src/test/kotlin/viaduct/tenant/codegen/bytecode/exercise/CreateValue.kt
use std::collections::{HashMap, HashSet};
use vd_tenant_api::global_id::GlobalID;
use vd_tenant_api::tests::execution_context_mocks::MockExecutionContext;
use vd_tenant_api::type_::Type;
use vd_tenant_api::node_object::NodeObject;
use vd_shared_codegen::km_utils::setter_name;
use vd_engine_api::engine_object_data_builder::EngineObjectDataBuilder;
use vd_engine_api::engine_schema::EngineSchema;
use vd_shared_viaductschema::viaduct_schema::ViaductSchema;
use crate::tests::edges_query_response::EdgesQueryResponse;
use crate::tests::builder_base::BuilderBase;
use crate::base_type_mapper::BaseTypeMapper;
use crate::base_type_mapper::ViaductBaseTypeMapper;
use crate::config::cfg;
use crate::backing_data::codegen_included_fields;
use crate::id::grt_name_for_id_param;
use crate::tests::text::I18nText;
use crate::tests::ugc_text::UGCText;

// Kotlin line 26
pub fn create_value_v2(receiver: HasDefaultValue, class_resolver: ClassResolver, schema: EngineSchema, value2: bool, base_type_mapper: BaseTypeMapper, class_loader: ClassLoader) -> Option<KotlinAny> { self.value_v2_from_generic_value(class_resolver, schema, self.create_generic_value(value2, if value2 { 2 } else { 1 }, vec![], base_type_mapper), class_loader) }

// Kotlin line 45
pub fn create_generic_value(receiver: HasDefaultValue, value2: bool, quit_count_down: i32, seen: Vec<HasDefaultValue>, base_type_mapper: BaseTypeMapper) -> Option<KotlinAny> {
    if self.type_.base_type_def.name == "Query".to_owned() {
        if self.type_.nullable_or_empty {
            return self.type_.null_or_empty();
        } else {
            let path = seen.todo!("translate CallExpression at Kotlin line 55");
            todo!("map exception to Result at Kotlin line 56");
        };
    };
    let cutoff_depth = if value2 { 4 } else { 2 };
    if cutoff_depth < seen.len() && self.type_.nullable_or_empty {
        return self.type_.null_or_empty();
    };
    let concrete_type_def: TypeDef = todo!("translate WhenExpression at Kotlin line 65");
    if (quit_count_down == 0 || (value2 && concrete_type_def.only_one_value())) && self.type_.nullable_or_empty {
        return self.type_.null_or_empty();
    };
    check_depth(seen);
    let hash = if value2 { 1 } else { 0 };
    let mut result: Option<KotlinAny> = if todo!("translate IsExpression at Kotlin line 93") {
        todo!("translate WhenExpression at Kotlin line 94");
    } else { if concrete_type_def.name == "I18nText".to_owned() && base_type_mapper.use_global_id_type_alias() {
        if value2 { I18nText::v2 } else { I18nText::v1 };
    } else { if todo!("translate IsExpression at Kotlin line 110") && concrete_type_def.supers.todo!("translate CallExpression at Kotlin line 110") && base_type_mapper.use_global_id_type_alias() {
        if value2 { EdgesQueryResponse::v2 } else { EdgesQueryResponse::v1 };
    } else { if concrete_type_def.name == "UGCText".to_owned() && base_type_mapper.use_global_id_type_alias() {
        if value2 { UGCText::v2 } else { UGCText::v1 };
    } else { if todo!("translate IsExpression at Kotlin line 114") {
        concrete_type_def.values.element_at(if !value2 {
            0;
        } else {
            concrete_type_def.values.count() - 1;
        }).name;
    } else { if todo!("translate IsExpression at Kotlin line 122") {
        concrete_type_def.create_generic_value(value2, quit_count_down, seen, self, base_type_mapper);
    } else {
        todo!("map exception to Result at Kotlin line 131");
    } } } } } };
    todo!("translate CallExpression at Kotlin line 133");
    return result;
}

// Kotlin line 139
fn create_generic_value(receiver: Record, value2: bool, quit_count_down: i32, seen: Vec<HasDefaultValue>, def: Option<HasDefaultValue>, base_type_mapper: BaseTypeMapper) -> RecordValue {
    let fields_to_generate = if cfg.is_has_clearable_fields_input_type(self) && value2 {
        self.codegen_included_fields.are_generated().todo!("translate CallExpression at Kotlin line 148");
    } else {
        self.codegen_included_fields.are_generated();
    };
    let field_values = fields_to_generate.todo!("translate CallExpression at Kotlin line 152");
    return RecordValue::new(self, field_values);
}

// Kotlin line 158
fn check_depth(seen: Vec<HasDefaultValue>) {
    if seen.len() < 100 { return };
    todo!("translate NamedFunction at Kotlin line 161");
    let path = seen.take(find_shortest_loop()).todo!("translate CallExpression at Kotlin line 170");
    todo!("map exception to Result at Kotlin line 171");
}

// Kotlin line 174
pub fn value_from_generic_value(receiver: HasDefaultValue, class_resolver: ClassResolver, generic_value: Option<KotlinAny>) -> Option<KotlinAny> {
    let mut base_value = generic_value;
    let mut actual_list_depth = 0;
    todo!("translate WhileExpression at Kotlin line 185");
    if base_value == None { return generic_value };
    let mut result: Option<KotlinAny> = todo!("translate WhenExpression at Kotlin line 191");
    todo!("translate CallExpression at Kotlin line 208");
    return result;
}

// Kotlin line 212
pub fn value_v2_from_generic_value(receiver: HasDefaultValue, class_resolver: ClassResolver, schema: EngineSchema, generic_value: Option<KotlinAny>, as_engine_object_data: bool, class_loader: ClassLoader) -> Option<KotlinAny> {
    let mut base_value = generic_value;
    let mut actual_list_depth = 0;
    todo!("translate WhileExpression at Kotlin line 226");
    if base_value == None { return generic_value };
    let mut result: Option<KotlinAny> = todo!("translate WhenExpression at Kotlin line 232");
    todo!("translate CallExpression at Kotlin line 280");
    return result;
}

// Kotlin line 284
pub fn generic_value_to_engine_object_data(class_resolver: ClassResolver, schema: EngineSchema, record_value: RecordValue) -> KotlinAny {
    let concrete_type_def = record_value.concrete_type_def;
    let engine_object_data_builder = EngineObjectDataBuilder::from(schema.schema.get_object_type(concrete_type_def.name));
    concrete_type_def.codegen_included_fields.todo!("translate CallExpression at Kotlin line 293");
    return engine_object_data_builder.build();
}

// Kotlin line 301
pub fn generic_value_to_value(class_resolver: ClassResolver, record_value: RecordValue) -> KotlinAny {
    let concrete_type_def = record_value.concrete_type_def;
    return if todo!("translate IsExpression at Kotlin line 307") {
        materialize_via_ctor(class_resolver, record_value);
    } else {
        materialize_via_builder(class_resolver, record_value);
    };
}

// Kotlin line 314
fn materialize_via_ctor(class_resolver: ClassResolver, record_value: RecordValue) -> KotlinAny {
    let concrete_type_def = record_value.concrete_type_def;
    let clazz = class_resolver.main_class_for(concrete_type_def.name);
    let concrete_name = clazz.canonical_name;
    let generated_fields = concrete_type_def.codegen_included_fields.are_generated();
    let ctors = clazz.constructors;
    let ctor_args_in_order = cfg.get_constructor_arg_order(clazz);
    let ctor = ctors.todo!("translate CallExpression at Kotlin line 324");
    if ctor == None {
        let counts = ctors.todo!("translate CallExpression at Kotlin line 329");
        todo!("map exception to Result at Kotlin line 330");
    };
    let result = todo!("translate TryExpression at Kotlin line 332");
    if cfg.is_has_clearable_fields_input_type(concrete_type_def) {
        generated_fields.todo!("translate CallExpression at Kotlin line 356").todo!("translate CallExpression at Kotlin line 358");
    };
    return result;
}

// Kotlin line 366
fn materialize_via_builder(class_resolver: ClassResolver, record_value: RecordValue) -> KotlinAny {
    let concrete_type_def = record_value.concrete_type_def;
    assert!(todo!("translate IsExpression at Kotlin line 372"));
    let clazz = class_resolver.builder_class_for(concrete_type_def.name);
    let ctor = clazz.declared_constructors.todo!("translate CallExpression at Kotlin line 374").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 375"));
    let b = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 377");
    concrete_type_def.codegen_included_fields.are_generated().todo!("translate CallExpression at Kotlin line 378");
    return b.build();
}

// Kotlin line 388
pub fn only_one_value(receiver: Vec<HasDefaultValue>, seen: Vec<HasDefaultValue>) -> bool {
    check_depth(seen);
    return self.todo!("translate CallExpression at Kotlin line 391");
}

// Kotlin line 394
fn only_one_value(receiver: TypeExpr<KotlinAny>, seen: Vec<HasDefaultValue>) -> bool { if self.nullable_or_empty {
    false;
} else {
    todo!("translate WhenExpression at Kotlin line 399");
} }

// Kotlin line 409
fn only_one_value(receiver: TypeDef) -> bool { if todo!("translate IsExpression at Kotlin line 410") && values.count() < 2 {
    true;
} else { if todo!("translate IsExpression at Kotlin line 412") {
    fields.only_one_value();
} else {
    false;
} } }

// Kotlin line 418
pub fn nullable_or_empty() -> bool { todo!("property initialization at Kotlin line 418") }

// Kotlin line 421
fn null_or_empty(receiver: TypeExpr<KotlinAny>) -> Option<KotlinAny> {
    if !nullable_or_empty { todo!("map exception to Result at Kotlin line 422") };
    let mut result: Option<KotlinAny> = None;
    if is_nullable { return result };
    let mut d = 0;
    todo!("translate DoWhileExpression at Kotlin line 426");
    if d < list_depth {
        return result;
    } else {
        return vec![];
    };
}

// Kotlin line 436
pub fn is_generated() -> bool { todo!("property initialization at Kotlin line 436") }

// Kotlin line 440
pub fn are_generated(receiver: Vec<Field>) -> Vec<HasDefaultValue> { self.todo!("translate CallExpression at Kotlin line 440") }

// Kotlin line 442
#[derive(Debug, Clone, PartialEq)]
pub struct RecordValue {
    pub concrete_type_def: Record,
    pub fields: HashMap<String, Option<KotlinAny>>,
    pub as_generic_map: HashMap<String, Option<KotlinAny>>,
}

impl RecordValue {
    pub fn new(concrete_type_def: Record, fields: HashMap<String, Option<KotlinAny>>) -> Self {
        Self { concrete_type_def, fields, as_generic_map: todo!("derive property at Kotlin line 451") }
    }

    fn unwrap(&self) -> Option<KotlinAny> { todo!("translate WhenExpression at Kotlin line 444") }
}
