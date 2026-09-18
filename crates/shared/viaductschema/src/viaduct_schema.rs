// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/ViaductSchema.kt
use std::collections::{HashMap, HashSet};
use vd_shared_utils::bit_vector::BitVector;
use vd_shared_utils::h_map::HMap;

// Kotlin line 6
pub trait ViaductSchema {
    fn types(&self) -> HashMap<String, TypeDef>;
    fn directives(&self) -> HashMap<String, Directive>;
    fn query_type_def(&self) -> Option<Object>;
    fn mutation_type_def(&self) -> Option<Object>;
    fn subscription_type_def(&self) -> Option<Object>;
    fn has_custom_schema(&self) -> bool { {
        if self.query_type_def != None && todo!("translate SafeQualifiedExpression at Kotlin line 108") != "Query".to_owned() { return true };
        if self.mutation_type_def != None && todo!("translate SafeQualifiedExpression at Kotlin line 109") != "Mutation".to_owned() { return true };
        if self.subscription_type_def != None && todo!("translate SafeQualifiedExpression at Kotlin line 110") != "Subscription".to_owned() { return true };
        return false;
    } }
    fn filter(&self, filter: SchemaFilter, schema_invariant_options: SchemaInvariantOptions) -> ViaductSchema { filtered_schema(filter, self.types.entries, self.directives.entries, schema_invariant_options, todo!("translate SafeQualifiedExpression at Kotlin line 138"), todo!("translate SafeQualifiedExpression at Kotlin line 139"), todo!("translate SafeQualifiedExpression at Kotlin line 140")) }
}

pub struct ViaductSchema_Empty {
    pub types: Inferred,
    pub directives: Inferred,
    pub query_type_def: Inferred,
    pub mutation_type_def: Inferred,
    pub subscription_type_def: Inferred,
}

impl ViaductSchema_Empty {
    pub fn new() -> Self {
        Self { types: HashMap::new(), directives: HashMap::new(), query_type_def: None, mutation_type_def: None, subscription_type_def: None }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductSchema_AppliedDirective<D> {
    pub directive: D,
    pub arguments: HashMap<String, Literal>,
    pub name: String,
}

impl<D> ViaductSchema_AppliedDirective<D> {
    pub fn new(directive: D, arguments: HashMap<String, Literal>) -> Self {
        Self { directive, arguments, name: todo!("derive property at Kotlin line 164") }
    }

    pub fn to_string(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 167") }
}

pub struct ViaductSchema_AppliedDirective_Companion {

}

impl ViaductSchema_AppliedDirective_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of<D>(&self, directive: D, arguments: HashMap<String, Literal>) -> Inferred { AppliedDirective::new(directive, arguments) }
}

pub trait ViaductSchema_Selection {
    fn subselections(&self) -> Vec<Selection>;
    fn directives(&self) -> Vec<AppliedDirective<KotlinAny>>;
}

pub trait ViaductSchema_Selection_Conditional {
    fn condition(&self) -> TypeDef;
}

pub trait ViaductSchema_Selection_Field {
    fn field_name(&self) -> String;
    fn arguments(&self) -> HashMap<String, Literal>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViaductSchema_TypeDefKind {
    ENUM,
    INPUT,
    INTERFACE,
    SCALAR,
    OBJECT,
    UNION
}

pub trait ViaductSchema_Directive {
    fn containing_schema(&self) -> ViaductSchema;
    fn name(&self) -> String;
    fn args(&self) -> Vec<DirectiveArg>;
    fn allowed_locations(&self) -> HashSet<Location>;
    fn is_repeatable(&self) -> bool;
    fn applied_directives(&self) -> Vec<AppliedDirective<KotlinAny>>;
    fn describe(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 240") }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ViaductSchema_Directive_Location {
    QUERY,
    MUTATION,
    SUBSCRIPTION,
    FIELD,
    FRAGMENT_DEFINITION,
    FRAGMENT_SPREAD,
    INLINE_FRAGMENT,
    VARIABLE_DEFINITION,
    SCHEMA,
    SCALAR,
    OBJECT,
    FIELD_DEFINITION,
    ARGUMENT_DEFINITION,
    INTERFACE,
    UNION,
    ENUM,
    ENUM_VALUE,
    INPUT_OBJECT,
    INPUT_FIELD_DEFINITION
}

#[derive(Debug, Clone, PartialEq)]
pub struct ViaductSchema_SourceLocation {
    pub source_name: String,
}

impl ViaductSchema_SourceLocation {
    pub fn new(source_name: String) -> Self {
        Self { source_name }
    }
}

pub trait ViaductSchema_Extension<D, M> {
    fn def(&self) -> D;
    fn members(&self) -> Vec<M>;
    fn is_base(&self) -> bool;
    fn applied_directives(&self) -> Vec<AppliedDirective<KotlinAny>>;
    fn source_location(&self) -> Option<SourceLocation>;
    fn has_applied_directive(&self, name: String) -> Inferred { self.applied_directives.todo!("translate CallExpression at Kotlin line 280") }
}

pub struct ViaductSchema_Extension_Companion {

}

impl ViaductSchema_Extension_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of<D, M>(&self, def: D, member_factory: Box<dyn Fn(Extension<D, M>) -> Vec<M>>, is_base: bool, applied_directives: Vec<AppliedDirective<KotlinAny>>, source_location: Option<SourceLocation>) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 289") }
}

pub trait ViaductSchema_ExtensionWithSupers<D, M> {
    fn supers(&self) -> Vec<Interface>;
}

pub struct ViaductSchema_ExtensionWithSupers_Companion {

}

impl ViaductSchema_ExtensionWithSupers_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of<D, M>(&self, def: D, member_factory: Box<dyn Fn(ExtensionWithSupers<D, M>) -> Vec<M>>, is_base: bool, applied_directives: Vec<AppliedDirective<KotlinAny>>, supers: Vec<Interface>, source_location: Option<SourceLocation>) -> Inferred { todo!("translate ObjectLiteralExpression at Kotlin line 310") }
}

pub trait ViaductSchema_Def {
    fn name(&self) -> String;
    fn description(&self) -> Option<String>;
    fn applied_directives(&self) -> Vec<AppliedDirective<KotlinAny>>;
    fn source_location(&self) -> Option<SourceLocation>;
    fn holder(&self) -> HMap;
    fn has_applied_directive(&self, name: String) -> Inferred { self.applied_directives.todo!("translate CallExpression at Kotlin line 334") }
    fn applied_directive_defs(&self) -> Vec<Directive> { self.applied_directives.todo!("translate CallExpression at Kotlin line 344") }
    fn describe(&self) -> String;
    fn unwrap_all(&self) -> Def { self }
}

pub trait ViaductSchema_TopLevelDef {

}

pub trait ViaductSchema_TypeDef {
    fn containing_schema(&self) -> ViaductSchema;
    fn kind(&self) -> TypeDefKind;
    fn extensions(&self) -> Vec<Extension<TypeDef, Def>>;
    fn is_simple(&self) -> bool { self.kind.is_simple }
    fn is_composite(&self) -> bool { self.kind.is_composite }
    fn is_output(&self) -> bool { self.kind.is_output }
    fn possible_object_types(&self) -> HashSet<Object>;
    fn as_type_expr(&self) -> TypeExpr<TypeDef>;
}

pub trait ViaductSchema_InputTypeDef {

}

pub trait ViaductSchema_OutputTypeDef {

}

pub trait ViaductSchema_SimpleTypeDef {

}

pub trait ViaductSchema_Scalar {
    fn kind(&self) -> Inferred { TypeDefKind::scalar }
    fn extensions(&self) -> Vec<Extension<Scalar, !>>;
    fn source_location(&self) -> Inferred { self.extensions.first_or_null().todo!("translate CallExpression at Kotlin line 395") }
    fn describe(&self) -> String { format!("Scalar<{}>", name) }
}

pub trait ViaductSchema_EnumValue {
    fn containing_def(&self) -> Enum;
    fn containing_extension(&self) -> Extension<Enum, EnumValue>;
    fn source_location(&self) -> Inferred { self.containing_extension.source_location }
    fn describe(&self) -> String { format!("EnumValue<{}>", name) }
}

pub trait ViaductSchema_Enum {
    fn kind(&self) -> Inferred { TypeDefKind::enum_ }
    fn values(&self) -> Vec<EnumValue>;
    fn extensions(&self) -> Vec<Extension<Enum, EnumValue>>;
    fn source_location(&self) -> Inferred { self.extensions.first_or_null().todo!("translate CallExpression at Kotlin line 416") }
    fn value(&self, name: String) -> Option<EnumValue>;
    fn describe(&self) -> String { format!("Enum<{}>", name) }
}

pub trait ViaductSchema_CompositeTypeDef {

}

pub trait ViaductSchema_Union {
    fn kind(&self) -> Inferred { TypeDefKind::union }
    fn extensions(&self) -> Vec<Extension<Union, Object>>;
    fn source_location(&self) -> Inferred { self.extensions.first_or_null().todo!("translate CallExpression at Kotlin line 432") }
    fn describe(&self) -> String { format!("Union<{}>", name) }
}

pub trait ViaductSchema_HasDefaultValue {
    fn containing_def(&self) -> Def;
    fn type_(&self) -> TypeExpr<TypeDef>;
    fn source_location(&self) -> Inferred { self.containing_def.source_location }
    fn default_value(&self) -> Literal;
    fn has_default(&self) -> bool;
    fn effective_default_value(&self) -> Literal { todo!("translate WhenExpression at Kotlin line 459") }
    fn has_effective_default(&self) -> Inferred { self.has_default || (self.type_.is_nullable && todo!("translate SafeQualifiedExpression at Kotlin line 468") != true) }
}

pub trait ViaductSchema_Arg {

}

pub trait ViaductSchema_FieldArg {
    fn containing_def(&self) -> Field;
    fn describe(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 476") }
}

pub trait ViaductSchema_DirectiveArg {
    fn containing_def(&self) -> Directive;
    fn describe(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 482") }
}

pub trait ViaductSchema_Field {
    fn containing_def(&self) -> Record;
    fn containing_extension(&self) -> Extension<Record, Field>;
    fn source_location(&self) -> Inferred { self.containing_extension.source_location }
    fn args(&self) -> Vec<FieldArg>;
    fn is_override(&self) -> bool;
    fn has_args(&self) -> Inferred { self.args.is_not_empty() }
    fn never_has_args(&self) -> bool;
    fn describe(&self) -> String { format!("Field<{}:{}>", name, type_) }
}

pub trait ViaductSchema_ObjectField {
    fn containing_def(&self) -> Object;
    fn containing_extension(&self) -> ExtensionWithSupers<Object, ObjectField>;
}

pub trait ViaductSchema_Record {
    fn fields(&self) -> Vec<Field>;
    fn extensions(&self) -> Vec<Extension<Record, Field>>;
    fn source_location(&self) -> Inferred { self.extensions.first_or_null().todo!("translate CallExpression at Kotlin line 524") }
    fn field(&self, name: String) -> Option<Field>;
    fn field(&self, path: Vec<String>) -> Field;
}

pub trait ViaductSchema_OutputRecord {
    fn extensions(&self) -> Vec<ExtensionWithSupers<OutputRecord, Field>>;
    fn supers(&self) -> Vec<Interface>;
}

pub trait ViaductSchema_Interface {
    fn kind(&self) -> Inferred { TypeDefKind::interface }
    fn extensions(&self) -> Vec<ExtensionWithSupers<Interface, Field>>;
    fn describe(&self) -> String { format!("Interface<{}>", name) }
}

pub trait ViaductSchema_Object {
    fn kind(&self) -> Inferred { TypeDefKind::object }
    fn extensions(&self) -> Vec<ExtensionWithSupers<Object, ObjectField>>;
    fn fields(&self) -> Vec<ObjectField>;
    fn unions(&self) -> Vec<Union>;
    fn field(&self, name: String) -> Option<ObjectField>;
    fn describe(&self) -> String { format!("Object<{}>", name) }
}

pub trait ViaductSchema_Input {
    fn kind(&self) -> Inferred { TypeDefKind::input }
    fn extensions(&self) -> Vec<Extension<Input, Field>>;
    fn describe(&self) -> String { format!("Input<{}>", name) }
}

pub struct ViaductSchema_TypeExpr<T> {
    pub base_type_def: T,
    pub base_type_nullable: bool,
    pub list_nullable: BitVector,
    pub is_simple: Inferred,
    pub is_list: Inferred,
    pub is_nullable: Inferred,
    pub list_depth: Inferred,
}

impl<T> ViaductSchema_TypeExpr<T> {
    pub fn new(base_type_def: T, base_type_nullable: bool, list_nullable: BitVector) -> Self {
        Self { base_type_def, base_type_nullable, list_nullable, is_simple: todo!("derive property at Kotlin line 621"), is_list: todo!("derive property at Kotlin line 623"), is_nullable: todo!("derive property at Kotlin line 624"), list_depth: todo!("derive property at Kotlin line 626") }
    }

    pub fn unwrap_lists(&self) -> TypeExpr<T> { TypeExpr::new(self.base_type_def, self.base_type_nullable, NO_WRAPPERS) }

    pub fn unwrap_list(&self) -> Option<TypeExpr<T>> { if self.list_nullable.len() == 0 {
        None;
    } else {
        TypeExpr::new(self.base_type_def, self.base_type_nullable, self.list_nullable.lsr());
    } }

    pub fn nullable_at_depth(&self, depth: i32) -> bool {
        assert!(todo!("translate BinaryExpression at Kotlin line 645"));
        return if self.is_list && depth < self.list_depth { self.list_nullable.get(depth) } else { self.base_type_nullable };
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> Inferred { todo!("translate IsExpression at Kotlin line 650") && self.base_type_def.name == other.base_type_def.name && self.base_type_nullable == other.base_type_nullable && self.list_nullable == other.list_nullable }

    pub fn hash_code(&self) -> Inferred { (31 * 31) * self.base_type_def.name.hash_code() + 31 * self.base_type_nullable.hash_code() + self.list_nullable.hash_code() }

    pub fn to_string(&self) -> String { todo!("translate StringTemplateExpression at Kotlin line 657") }
}

pub struct ViaductSchema_TypeExpr_Companion {
    pub no_wrappers: Inferred,
}

impl ViaductSchema_TypeExpr_Companion {
    pub fn new() -> Self {
        Self { no_wrappers: BitVector::new(0) }
    }
}

pub struct ViaductSchema_Companion {
    pub viaduct_ignore_symbol: String,
    pub null: NullLiteral,
    pub true_: TrueLiteral,
    pub false_: FalseLiteral,
}

impl ViaductSchema_Companion {
    pub fn new() -> Self {
        Self { viaduct_ignore_symbol: "VIADUCT_IGNORE".to_owned(), null: NullLiteral::new(), true_: TrueLiteral::new(), false_: FalseLiteral::new() }
    }

    pub fn field<T>(&self, rec: Record, path: Vec<String>) -> T {
        let path_iter = path.iterator();
        if !path_iter.has_next() { todo!("map exception to Result at Kotlin line 694") };
        let mut i = 0;
        let mut result: Option<Field> = rec.field(path_iter.next());
        todo!("translate WhileExpression at Kotlin line 697");
        return todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 705");
    }

    pub fn is_override(&self, field: Field) -> bool {
        let containing_def = field.containing_def;
        if todo!("translate IsExpression at Kotlin line 711") { return false };
        todo!("translate ForExpression at Kotlin line 712");
        return false;
    }
}

pub trait ViaductSchema_Literal {
    fn value(&self) -> Option<KotlinAny>;
}

pub struct ViaductSchema_NullLiteral {
    pub value: Option<KotlinAny>,
}

impl ViaductSchema_NullLiteral {
    pub fn new() -> Self {
        Self { value: None }
    }

    pub fn to_string(&self) -> String { "null".to_owned() }

    pub fn equals(&self, other: Option<KotlinAny>) -> Inferred { todo!("translate IsExpression at Kotlin line 761") }

    pub fn hash_code(&self) -> i32 { 0 }
}

pub trait ViaductSchema_BooleanLiteral {
    fn value(&self) -> bool;
}

pub struct ViaductSchema_TrueLiteral {
    pub value: bool,
}

impl ViaductSchema_TrueLiteral {
    pub fn new() -> Self {
        Self { value: true }
    }

    pub fn to_string(&self) -> String { "true".to_owned() }

    pub fn equals(&self, other: Option<KotlinAny>) -> Inferred { todo!("translate IsExpression at Kotlin line 785") }

    pub fn hash_code(&self) -> i32 { 1 }
}

pub struct ViaductSchema_FalseLiteral {
    pub value: bool,
}

impl ViaductSchema_FalseLiteral {
    pub fn new() -> Self {
        Self { value: false }
    }

    pub fn to_string(&self) -> String { "false".to_owned() }

    pub fn equals(&self, other: Option<KotlinAny>) -> Inferred { todo!("translate IsExpression at Kotlin line 800") }

    pub fn hash_code(&self) -> i32 { 0 }
}

pub struct ViaductSchema_StringLiteral {
    content: String,
    pub value: String,
    m_to_string: Option<String>,
}

impl ViaductSchema_StringLiteral {
    pub fn new(content: String) -> Self {
        Self { content, value: todo!("derive property at Kotlin line 814"), m_to_string: None }
    }

    pub fn to_string(&self) -> String {
        let mut result = self.m_to_string;
        if result == None {
            result = quote_and_escape(self.content);
            self.m_to_string = result;
        };
        return result;
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> Inferred { todo!("translate IsExpression at Kotlin line 828") && self.content == other.content }

    pub fn hash_code(&self) -> Inferred { self.content.hash_code() }
}

pub struct ViaductSchema_StringLiteral_Companion {

}

impl ViaductSchema_StringLiteral_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of(&self, content: String) -> Inferred { StringLiteral::new(content) }

    fn quote_and_escape(&self, s: String) -> String {
        let sb = StringBuilder::new(s.len() + 2);
        sb.append('"');
        todo!("translate ForExpression at Kotlin line 844");
        sb.append('"');
        return sb.to_string();
    }
}

pub struct ViaductSchema_IntLiteral {
    literal: String,
    m_value: Option<BigInteger>,
    pub value: BigInteger,
}

impl ViaductSchema_IntLiteral {
    pub fn new(literal: String) -> Self {
        Self { literal, m_value: None, value: todo!("derive property at Kotlin line 884") }
    }

    pub fn to_string(&self) -> Inferred { self.literal }

    pub fn equals(&self, other: Option<KotlinAny>) -> Inferred { todo!("translate IsExpression at Kotlin line 896") && self.literal == other.literal }

    pub fn hash_code(&self) -> Inferred { self.literal.hash_code() }
}

pub struct ViaductSchema_IntLiteral_Companion {
    int_pattern: Inferred,
}

impl ViaductSchema_IntLiteral_Companion {
    pub fn new() -> Self {
        Self { int_pattern: Regex::new(todo!("translate StringTemplateExpression at Kotlin line 903")) }
    }

    pub fn of(&self, literal: String) -> IntLiteral {
        todo!("translate CallExpression at Kotlin line 913");
        return IntLiteral::new(literal);
    }
}

pub struct ViaductSchema_FloatLiteral {
    literal: String,
    m_value: Option<BigDecimal>,
    pub value: BigDecimal,
}

impl ViaductSchema_FloatLiteral {
    pub fn new(literal: String) -> Self {
        Self { literal, m_value: None, value: todo!("derive property at Kotlin line 936") }
    }

    pub fn to_string(&self) -> Inferred { self.literal }

    pub fn equals(&self, other: Option<KotlinAny>) -> Inferred { todo!("translate IsExpression at Kotlin line 948") && self.literal == other.literal }

    pub fn hash_code(&self) -> Inferred { self.literal.hash_code() }
}

pub struct ViaductSchema_FloatLiteral_Companion {
    float_pattern: Inferred,
}

impl ViaductSchema_FloatLiteral_Companion {
    pub fn new() -> Self {
        Self { float_pattern: Regex::new(todo!("translate StringTemplateExpression at Kotlin line 957")) }
    }

    pub fn of(&self, literal: String) -> FloatLiteral {
        todo!("translate CallExpression at Kotlin line 967");
        todo!("translate CallExpression at Kotlin line 971");
        return FloatLiteral::new(literal);
    }
}

pub trait ViaductSchema_EnumLit {
    fn literal(&self) -> String;
    fn value(&self) -> String { self.literal }
    fn to_string(&self) -> Inferred { self.literal }
    fn equals(&self, other: Option<KotlinAny>) -> Inferred { todo!("translate IsExpression at Kotlin line 999") && self.literal == other.literal }
    fn hash_code(&self) -> Inferred { self.literal.hash_code() }
}

pub struct ViaductSchema_EnumLit_Companion {
    name_pattern: Inferred,
    reserved: Inferred,
}

impl ViaductSchema_EnumLit_Companion {
    pub fn new() -> Self {
        Self { name_pattern: Regex::new(todo!("translate StringTemplateExpression at Kotlin line 1005")), reserved: set_of("true".to_owned(), "false".to_owned(), "null".to_owned()) }
    }

    pub fn of(&self, literal: String) -> EnumLit {
        todo!("translate CallExpression at Kotlin line 1016");
        todo!("translate CallExpression at Kotlin line 1019");
        return EnumLit::new(literal);
    }
}

pub struct ViaductSchema_ListLiteral {
    elements: Vec<Literal>,
    m_value: Option<Vec<Option<KotlinAny>>>,
    pub value: Vec<Option<KotlinAny>>,
}

impl ViaductSchema_ListLiteral {
    pub fn new(elements: Vec<Literal>) -> Self {
        Self { elements, m_value: None, value: todo!("derive property at Kotlin line 1042") }
    }

    pub fn to_string(&self) -> String {
        let sb = StringBuilder::new();
        sb.append('[');
        self.elements.todo!("translate CallExpression at Kotlin line 1055");
        sb.append(']');
        return sb.to_string();
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> Inferred { todo!("translate IsExpression at Kotlin line 1063") && self.elements == other.elements }

    pub fn hash_code(&self) -> Inferred { self.elements.hash_code() }
}

pub struct ViaductSchema_ListLiteral_Companion {

}

impl ViaductSchema_ListLiteral_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of(&self, elements: Vec<Literal>) -> Inferred { ListLiteral::new(elements) }
}

pub struct ViaductSchema_ObjectLiteral {
    field_map: HashMap<String, Literal>,
    m_value: Option<HashMap<String, Option<KotlinAny>>>,
    pub value: HashMap<String, Option<KotlinAny>>,
}

impl ViaductSchema_ObjectLiteral {
    pub fn new(field_map: HashMap<String, Literal>) -> Self {
        Self { field_map, m_value: None, value: todo!("derive property at Kotlin line 1095") }
    }

    pub fn to_string(&self) -> String {
        let sb = StringBuilder::new();
        sb.append('{');
        self.field_map.entries.todo!("translate CallExpression at Kotlin line 1108");
        sb.append('}');
        return sb.to_string();
    }

    pub fn equals(&self, other: Option<KotlinAny>) -> Inferred { todo!("translate IsExpression at Kotlin line 1118") && self.field_map == other.field_map }

    pub fn hash_code(&self) -> Inferred { self.field_map.hash_code() }
}

pub struct ViaductSchema_ObjectLiteral_Companion {

}

impl ViaductSchema_ObjectLiteral_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn of(&self, fields: HashMap<String, Literal>) -> Inferred { ObjectLiteral::new(fields) }
}
