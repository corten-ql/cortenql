// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/DefinitionsDecoder.kt
use std::collections::{HashMap, HashSet};
use crate::invalid_schema_exception::InvalidSchemaException;
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use vd_shared_utils::h_map::HMap;

// Kotlin line 8
pub struct DefinitionsDecoder {
    pub data: BInputStream,
    identifiers: IdentifiersDecoder,
    types: TypeExpressionsDecoder,
    source_locations: SourceLocationsDecoder,
    descriptions: DescriptionsDecoder,
    constants: ConstantsDecoder,
    pub query_type_def: Option<Object>,
    pub mutation_type_def: Option<Object>,
    pub subscription_type_def: Option<Object>,
}

impl DefinitionsDecoder {
    pub fn new(data: BInputStream, identifiers: IdentifiersDecoder, types: TypeExpressionsDecoder, source_locations: SourceLocationsDecoder, descriptions: DescriptionsDecoder, constants: ConstantsDecoder) -> Self {
        Self { data, identifiers, types, source_locations, descriptions, constants, query_type_def: todo!("derive property at Kotlin line 23"), mutation_type_def: todo!("derive property at Kotlin line 24"), subscription_type_def: todo!("derive property at Kotlin line 25") }
    }

    fn validate_all_applied_directives(&self) {
        let directives = self.identifiers.directives;
        todo!("translate ForExpression at Kotlin line 158");
    }

    fn lookup_root_type(&self, name: Option<String>, root_kind: String) -> Option<Object> {
        if name == None { return None };
        let type_def = self.identifiers.types[name].unwrap_or_else(|| todo!("map exception to Result at Kotlin line 176"));
        if todo!("translate IsExpression at Kotlin line 177") {
            todo!("map exception to Result at Kotlin line 178");
        };
        return type_def;
    }

    pub fn type_def<T>(&self, ref_plus: i32) -> T {
        let name = self.identifiers.get(ref_plus);
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 187").unwrap_or_else(|| todo!("map exception to Result at Kotlin line 188"));
    }

    pub fn decode_type_def_list(&self, has_list: bool) -> Vec<TypeDef> {
        if !has_list { return vec![] };
        let mut v = self.data.read_int();
        if v == EMPTY_LIST_MARKER {
            return vec![];
        };
        return todo!("translate CallExpression at Kotlin line 201");
    }

    pub fn decode_default_value(&self, has_default_value: bool) -> Option<Literal> { if has_default_value {
        self.constants.decode_constant(todo!("translate BinaryExpression at Kotlin line 212"));
    } else {
        None;
    } }

    pub fn decode_field_or_arg<D, T>(&self, container: D, ref_plus: FieldRefPlus, create: Box<dyn Fn(D, String, TypeExpr<TypeDef>, Vec<AppliedDirective<KotlinAny>>, bool, Option<Literal>, HMap, Option<String>) -> T>) -> T {
        let name = self.identifiers.get(ref_plus.get_index());
        let description = self.descriptions.get(self.data.read_int());
        let applied_directives = decode_applied_directives(ref_plus.has_applied_directives());
        let type_ = self.types.get(self.data.read_int());
        let has_default = ref_plus.has_default_value();
        let default_value = decode_default_value(has_default);
        return create(container, name, type_, applied_directives, has_default, default_value, HMap::singleton(None), description);
    }

    pub fn decode_output_field(&self, container: Extension<Record, Field>, ref_plus: FieldRefPlus) -> Field {
        let name = self.identifiers.get(ref_plus.get_index());
        let description = self.descriptions.get(self.data.read_int());
        let applied_directives = decode_applied_directives(ref_plus.has_applied_directives());
        let type_ = self.types.get(self.data.read_int());
        let has_default = ref_plus.has_default_value();
        let default_value = decode_default_value(has_default);
        let has_args = ref_plus.has_arguments();
        return SchemaWithData::Field::new(container, name, type_, applied_directives, has_default, default_value, description, todo!("translate LambdaExpression at Kotlin line 263"));
    }

    pub fn decode_object_field(&self, container: ExtensionWithSupers<Object, ObjectField>, ref_plus: FieldRefPlus) -> ObjectField {
        let name = self.identifiers.get(ref_plus.get_index());
        let description = self.descriptions.get(self.data.read_int());
        let applied_directives = decode_applied_directives(ref_plus.has_applied_directives());
        let type_ = self.types.get(self.data.read_int());
        let has_default = ref_plus.has_default_value();
        let default_value = decode_default_value(has_default);
        let has_args = ref_plus.has_arguments();
        return SchemaWithData::ObjectField::new(container, name, type_, applied_directives, has_default, default_value, description, todo!("translate LambdaExpression at Kotlin line 293"));
    }

    pub fn decode_input_like_field_list<D, T>(&self, container: D, create: Box<dyn Fn(D, String, TypeExpr<TypeDef>, Vec<AppliedDirective<KotlinAny>>, bool, Option<Literal>, HMap, Option<String>) -> T>) -> Vec<T> {
        let mut v = self.data.read_int();
        if v == EMPTY_LIST_MARKER { return vec![] };
        return todo!("translate CallExpression at Kotlin line 317");
    }

    pub fn decode_applied_directives(&self, has_applied_directives: bool) -> Vec<AppliedDirective<KotlinAny>> {
        if !has_applied_directives { return vec![] };
        return todo!("translate CallExpression at Kotlin line 344");
    }

    pub fn decode_scalar_extension_list(&self, def: Scalar) -> Vec<Extension<Scalar, !>> { todo!("translate CallExpression at Kotlin line 400") }

    pub fn decode_extension_list<D, M>(&self, def: D, block: Box<dyn Fn(Extension<D, M>, i32) -> M>) -> Vec<Extension<D, M>> { todo!("translate CallExpression at Kotlin line 424") }

    pub fn decode_extension_list_with_supers<D, M>(&self, def: D, block: Box<dyn Fn(ExtensionWithSupers<D, M>, i32) -> M>) -> Vec<ExtensionWithSupers<D, M>> { todo!("translate CallExpression at Kotlin line 463") }
}

// Kotlin line 518
fn validate_applied_directives(receiver: HashMap<String, Directive>, applied_directives: Vec<AppliedDirective<KotlinAny>>, context: String) {
    todo!("translate ForExpression at Kotlin line 526");
}

// Kotlin line 543
pub fn validate_applied_directives(receiver: HashMap<String, Directive>, type_def: TypeDef) {
    todo!("translate WhenExpression at Kotlin line 547");
}
