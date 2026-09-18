// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/binary/SchemaInfo.kt
use std::collections::{HashMap, HashSet};
use crate::viaduct_schema::ViaductSchema;

// Kotlin line 6
#[derive(Debug, Clone, PartialEq)]
pub struct DefinitionStub {
    pub identifier_index: i32,
    pub kind_code: i32,
}

impl DefinitionStub {
    pub fn new(identifier_index: i32, kind_code: i32) -> Self {
        Self { identifier_index, kind_code }
    }
}

// Kotlin line 14
pub struct SchemaInfo {
    pub input_schema: ViaductSchema,
    constants_encoder_builder: Builder,
    pub identifiers: Vec<String>,
    pub source_names: Vec<String>,
    pub source_name_count: i32,
    pub descriptions: Vec<String>,
    pub description_count: i32,
    pub type_exprs: HashMap<TypeExpr<KotlinAny>, i32>,
    pub definition_stubs: Vec<DefinitionStub>,
    pub max_identifier_or_source_name_len: i32,
    pub identifier_bytes: i32,
    pub source_name_bytes: i32,
    pub description_bytes: i32,
    identifier_set: Inferred,
    source_name_set: Inferred,
    description_map: Inferred,
    type_expr_map: Inferred,
}

impl SchemaInfo {
    pub fn new(input_schema: ViaductSchema, constants_encoder_builder: Builder) -> Self {
        Self { input_schema, constants_encoder_builder, identifiers: todo!("derive property at Kotlin line 21"), source_names: todo!("derive property at Kotlin line 23"), source_name_count: todo!("derive property at Kotlin line 25"), descriptions: todo!("derive property at Kotlin line 28"), description_count: todo!("derive property at Kotlin line 30"), type_exprs: todo!("derive property at Kotlin line 33"), definition_stubs: todo!("derive property at Kotlin line 42"), max_identifier_or_source_name_len: 0, identifier_bytes: 0, source_name_bytes: 0, description_bytes: 0, identifier_set: sorted_set_of(), source_name_set: sorted_set_of(), description_map: linked_map_of(), type_expr_map: HashMap::new() }
    }

    pub fn identifier_index(&self, name: String) -> Inferred { self.identifiers.binary_search(name).todo!("translate CallExpression at Kotlin line 84") }

    pub fn source_name_index(&self, source_name: Option<String>) -> i32 {
        if source_name == None { return 0 };
        let idx = self.source_names.binary_search(source_name);
        if idx < 0 { todo!("map exception to Result at Kotlin line 91") };
        return idx + 1;
    }

    pub fn description_index(&self, description: Option<String>) -> i32 {
        if description == None { return 0 };
        return self.description_map[description].unwrap_or_else(|| todo!("map exception to Result at Kotlin line 98"));
    }

    fn visit_directive(&self, d: Directive) {
        add_identifier(d.name);
        add_source_name(todo!("translate SafeQualifiedExpression at Kotlin line 141"));
        add_description(d.description);
        todo!("translate ForExpression at Kotlin line 143");
    }

    fn visit_enum(&self, e: Enum) {
        add_type_def(e);
        todo!("translate ForExpression at Kotlin line 149");
        todo!("translate ForExpression at Kotlin line 153");
    }

    fn visit_input(&self, i: Input) {
        add_type_def(i);
        todo!("translate ForExpression at Kotlin line 163");
        todo!("translate ForExpression at Kotlin line 167");
    }

    fn visit_interface(&self, i: Interface) {
        add_type_def(i);
        todo!("translate ForExpression at Kotlin line 173");
        todo!("translate ForExpression at Kotlin line 177");
    }

    fn visit_object(&self, o: Object) {
        add_type_def(o);
        todo!("translate ForExpression at Kotlin line 183");
        todo!("translate ForExpression at Kotlin line 187");
    }

    fn visit_scalar(&self, s: Scalar) -> Inferred { add_type_def(s) }

    fn visit_union(&self, u: Union) {
        add_type_def(u);
        todo!("translate ForExpression at Kotlin line 195");
    }

    fn visit_applied_directives(&self, applied_directives: Vec<AppliedDirective<KotlinAny>>) {
        todo!("translate ForExpression at Kotlin line 205");
    }

    fn visit_arg(&self, a: Arg) {
        add_identifier(a.name);
        add_type_expr(a.type_);
        add_constant(a);
        add_description(a.description);
        visit_applied_directives(a.applied_directives);
    }

    fn visit_field(&self, f: Field) {
        add_identifier(f.name);
        add_type_expr(f.type_);
        add_description(f.description);
        if todo!("translate IsExpression at Kotlin line 227") && f.has_default {
            add_constant_value(f.default_value);
        };
        todo!("translate ForExpression at Kotlin line 230");
        visit_applied_directives(f.applied_directives);
    }

    fn add_identifier(&self, s: String) {
        let l = s.len();
        if self.max_identifier_or_source_name_len < l { self.max_identifier_or_source_name_len = l };
        if self.identifier_set.add(s) { self.identifier_bytes += (l + 1) };
    }

    fn add_source_name(&self, source_name: Option<String>) {
        if source_name != None && self.source_name_set.add(source_name) {
            let byte_len = Utf8::encoded_length(source_name);
            if self.max_identifier_or_source_name_len < byte_len { self.max_identifier_or_source_name_len = byte_len };
            self.source_name_bytes += (byte_len + 1);
        };
    }

    fn add_description(&self, description: Option<String>) {
        if description != None && todo!("translate BinaryExpression at Kotlin line 252") {
            self.description_map[description] = self.description_map.len() + 1;
            let byte_len = Utf8::encoded_length(description);
            if self.max_identifier_or_source_name_len < byte_len { self.max_identifier_or_source_name_len = byte_len };
            self.description_bytes += (byte_len + 1);
        };
    }

    fn add_constant(&self, arg: Arg) {
        if arg.has_default {
            add_constant_value(arg.default_value);
        };
    }

    fn add_constant_value(&self, value: Literal) {
        let constant_repr = ValueStringConverter::value_to_string(value);
        extract_identifiers_from_constant(constant_repr);
        self.constants_encoder_builder.add_value(constant_repr);
    }

    fn extract_identifiers_from_constant(&self, repr: Option<KotlinAny>) {
        todo!("translate WhenExpression at Kotlin line 282");
    }

    fn add_type_expr(&self, te: TypeExpr<KotlinAny>) {
        self.type_expr_map.put(te, 1 + self.type_expr_map.get_or_default(te, 0));
    }

    fn add_type_def(&self, td: TypeDef) {
        add_identifier(td.name);
        add_source_name(todo!("translate SafeQualifiedExpression at Kotlin line 300"));
        add_description(td.description);
        visit_applied_directives(td.applied_directives);
    }
}
