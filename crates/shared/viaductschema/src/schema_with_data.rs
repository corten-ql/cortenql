// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/SchemaWithData.kt
use std::collections::{HashMap, HashSet};
use vd_shared_utils::h_map::HMap;

// Kotlin line 5
pub struct SchemaWithData {
    m_directives: Option<HashMap<String, Directive>>,
    m_types: Option<HashMap<String, TypeDef>>,
    m_query_type_def: Option<Object>,
    m_mutation_type_def: Option<Object>,
    m_subscription_type_def: Option<Object>,
    pub directives: HashMap<String, Directive>,
    pub types: HashMap<String, TypeDef>,
    pub query_type_def: Option<Object>,
    pub mutation_type_def: Option<Object>,
    pub subscription_type_def: Option<Object>,
}

impl SchemaWithData {
    pub fn new() -> Self {
        Self { m_directives: None, m_types: None, m_query_type_def: None, m_mutation_type_def: None, m_subscription_type_def: None, directives: todo!("derive property at Kotlin line 28"), types: todo!("derive property at Kotlin line 29"), query_type_def: todo!("derive property at Kotlin line 30"), mutation_type_def: todo!("derive property at Kotlin line 31"), subscription_type_def: todo!("derive property at Kotlin line 32") }
    }

    pub fn populate(&self, directives: HashMap<String, Directive>, types: HashMap<String, TypeDef>, query_type_def: Option<Object>, mutation_type_def: Option<Object>, subscription_type_def: Option<Object>) {
        todo!("translate CallExpression at Kotlin line 41");
        self.m_directives = directives;
        self.m_types = types;
        self.m_query_type_def = query_type_def;
        self.m_mutation_type_def = mutation_type_def;
        self.m_subscription_type_def = subscription_type_def;
        Field::populate_never_has_args(types.values);
    }

    pub fn to_string(&self) -> Inferred { self.types.to_string() }
}

pub trait SchemaWithData_Def {
    fn description(&self) -> Option<String>;
    fn has_applied_directive(&self, name: String) -> Inferred { applied_directives.todo!("translate CallExpression at Kotlin line 60") }
    fn unwrap_all(&self) -> Def { todo!("translate SafeQualifiedExpression at Kotlin line 67").unwrap_or_else(|| self) }
}

pub struct SchemaWithData_DefBase {

}

impl SchemaWithData_DefBase {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn to_string(&self) -> Inferred { describe() }
}

pub struct SchemaWithData_TopLevelDef {

}

impl SchemaWithData_TopLevelDef {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SchemaWithData_HasDefaultValue {
    pub containing_def: Def,
    pub m_default_value: Option<Literal>,
    pub default_value: Literal,
}

impl SchemaWithData_HasDefaultValue {
    pub fn new() -> Self {
        Self { containing_def: todo!("derive property at Kotlin line 85"), m_default_value: todo!("derive property at Kotlin line 87"), default_value: todo!("derive property at Kotlin line 89") }
    }
}

pub struct SchemaWithData_Arg {

}

impl SchemaWithData_Arg {
    pub fn new() -> Self {
        Self {  }
    }
}

pub struct SchemaWithData_DirectiveArg {
    pub containing_def: Directive,
    pub name: String,
    pub type_: TypeExpr<TypeDef>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub has_default: bool,
    pub m_default_value: Option<Literal>,
    pub holder: HMap,
    pub description: Option<String>,
}

impl SchemaWithData_DirectiveArg {
    pub fn new(containing_def: Directive, name: String, type_: TypeExpr<TypeDef>, applied_directives: Vec<AppliedDirective<KotlinAny>>, has_default: bool, m_default_value: Option<Literal>, holder: HMap, description: Option<String>) -> Self {
        Self { containing_def, name, type_, applied_directives, has_default, m_default_value, holder, description }
    }
}

pub struct SchemaWithData_FieldArg {
    pub containing_def: Field,
    pub name: String,
    pub type_: TypeExpr<TypeDef>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub has_default: bool,
    pub m_default_value: Option<Literal>,
    pub holder: HMap,
    pub description: Option<String>,
}

impl SchemaWithData_FieldArg {
    pub fn new(containing_def: Field, name: String, type_: TypeExpr<TypeDef>, applied_directives: Vec<AppliedDirective<KotlinAny>>, has_default: bool, m_default_value: Option<Literal>, holder: HMap, description: Option<String>) -> Self {
        Self { containing_def, name, type_, applied_directives, has_default, m_default_value, holder, description }
    }
}

pub struct SchemaWithData_EnumValue {
    pub containing_extension: Extension<Enum, EnumValue>,
    pub name: String,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub holder: HMap,
    pub description: Option<String>,
    pub containing_def: Enum,
}

impl SchemaWithData_EnumValue {
    pub fn new(containing_extension: Extension<Enum, EnumValue>, name: String, applied_directives: Vec<AppliedDirective<KotlinAny>>, holder: HMap, description: Option<String>) -> Self {
        Self { containing_extension, name, applied_directives, holder, description, containing_def: todo!("derive property at Kotlin line 129") }
    }
}

pub struct SchemaWithData_Field {
    pub containing_extension: Extension<Record, Field>,
    pub name: String,
    pub type_: TypeExpr<TypeDef>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub has_default: bool,
    pub m_default_value: Option<Literal>,
    pub holder: HMap,
    pub description: Option<String>,
    pub args_factory: Box<dyn Fn(Field) -> Vec<FieldArg>>,
    pub args: Vec<FieldArg>,
    m_never_has_args: bool,
    pub is_override: bool,
    pub containing_def: Record,
}

impl SchemaWithData_Field {
    pub fn new(containing_extension: Extension<Record, Field>, name: String, type_: TypeExpr<TypeDef>, applied_directives: Vec<AppliedDirective<KotlinAny>>, has_default: bool, m_default_value: Option<Literal>, holder: HMap, description: Option<String>, args_factory: Box<dyn Fn(Field) -> Vec<FieldArg>>) -> Self {
        Self { containing_extension, name, type_, applied_directives, has_default, m_default_value, holder, description, args_factory, args: args_factory(self), m_never_has_args: self.args.is_empty(), is_override: todo!("derive property at Kotlin line 174"), containing_def: todo!("derive property at Kotlin line 176") }
    }

    pub fn never_has_args(&self) -> bool { self.m_never_has_args }
}

pub struct SchemaWithData_Field_Companion {

}

impl SchemaWithData_Field_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn populate_never_has_args(&self, types: Vec<TypeDef>) {
        todo!("translate ForExpression at Kotlin line 145");
    }
}

pub struct SchemaWithData_ObjectField {
    pub containing_extension: ExtensionWithSupers<Object, ObjectField>,
    pub name: String,
    pub type_: TypeExpr<TypeDef>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub has_default: bool,
    pub default_value: Option<Literal>,
    pub holder: HMap,
    pub description: Option<String>,
    pub args_factory: Box<dyn Fn(Field) -> Vec<FieldArg>>,
    pub containing_def: Object,
}

impl SchemaWithData_ObjectField {
    pub fn new(containing_extension: ExtensionWithSupers<Object, ObjectField>, name: String, type_: TypeExpr<TypeDef>, applied_directives: Vec<AppliedDirective<KotlinAny>>, has_default: bool, default_value: Option<Literal>, holder: HMap, description: Option<String>, args_factory: Box<dyn Fn(Field) -> Vec<FieldArg>>) -> Self {
        Self { containing_extension, name, type_, applied_directives, has_default, default_value, holder, description, args_factory, containing_def: todo!("derive property at Kotlin line 201") }
    }
}

pub struct SchemaWithData_Directive {
    pub containing_schema: SchemaWithData,
    pub name: String,
    pub holder: HMap,
    m_source_location: Option<SourceLocation>,
    m_is_repeatable: Option<bool>,
    m_allowed_locations: Option<HashSet<Location>>,
    m_args: Option<Vec<DirectiveArg>>,
    m_description: Option<String>,
    pub source_location: Option<SourceLocation>,
    pub is_repeatable: bool,
    pub allowed_locations: HashSet<Location>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub args: Vec<DirectiveArg>,
    pub description: Option<String>,
}

impl SchemaWithData_Directive {
    pub fn new(containing_schema: SchemaWithData, name: String, holder: HMap) -> Self {
        Self { containing_schema, name, holder, m_source_location: None, m_is_repeatable: None, m_allowed_locations: None, m_args: None, m_description: None, source_location: todo!("derive property at Kotlin line 219"), is_repeatable: todo!("derive property at Kotlin line 220"), allowed_locations: todo!("derive property at Kotlin line 221"), applied_directives: todo!("derive property at Kotlin line 222"), args: todo!("derive property at Kotlin line 223"), description: todo!("derive property at Kotlin line 224") }
    }

    pub fn populate(&self, is_repeatable: bool, allowed_locations: HashSet<Location>, source_location: Option<SourceLocation>, args: Vec<DirectiveArg>, description: Option<String>) {
        todo!("translate CallExpression at Kotlin line 233");
        self.m_is_repeatable = is_repeatable;
        self.m_allowed_locations = allowed_locations;
        self.m_source_location = source_location;
        self.m_args = args;
        self.m_description = description;
    }
}

pub struct SchemaWithData_TypeDef {
    pub containing_schema: SchemaWithData,
    pub possible_object_types: HashSet<Object>,
}

impl SchemaWithData_TypeDef {
    pub fn new() -> Self {
        Self { containing_schema: todo!("derive property at Kotlin line 247"), possible_object_types: todo!("derive property at Kotlin line 251") }
    }

    pub fn as_type_expr(&self) -> TypeExpr<TypeDef> { ViaductSchema::TypeExpr::new(self) }
}

pub struct SchemaWithData_Scalar {
    pub containing_schema: SchemaWithData,
    pub name: String,
    pub holder: HMap,
    m_extensions: Option<Vec<Extension<Scalar, !>>>,
    m_description: Option<String>,
    pub extensions: Vec<Extension<Scalar, !>>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub source_location: Option<SourceLocation>,
    pub description: Option<String>,
}

impl SchemaWithData_Scalar {
    pub fn new(containing_schema: SchemaWithData, name: String, holder: HMap) -> Self {
        Self { containing_schema, name, holder, m_extensions: None, m_description: None, extensions: todo!("derive property at Kotlin line 266"), applied_directives: todo!("derive property at Kotlin line 267"), source_location: todo!("derive property at Kotlin line 268"), description: todo!("derive property at Kotlin line 269") }
    }

    pub fn populate(&self, extensions: Vec<Extension<Scalar, !>>, description: Option<String>) {
        todo!("translate CallExpression at Kotlin line 275");
        todo!("translate CallExpression at Kotlin line 276");
        self.m_extensions = extensions;
        self.m_description = description;
    }
}

pub struct SchemaWithData_Enum {
    pub containing_schema: SchemaWithData,
    pub name: String,
    pub holder: HMap,
    m_applied_directives: Option<Vec<AppliedDirective<KotlinAny>>>,
    m_extensions: Option<Vec<Extension<Enum, EnumValue>>>,
    m_values: Option<Vec<EnumValue>>,
    m_description: Option<String>,
    pub source_location: Option<SourceLocation>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub extensions: Vec<Extension<Enum, EnumValue>>,
    pub values: Vec<EnumValue>,
    pub description: Option<String>,
}

impl SchemaWithData_Enum {
    pub fn new(containing_schema: SchemaWithData, name: String, holder: HMap) -> Self {
        Self { containing_schema, name, holder, m_applied_directives: None, m_extensions: None, m_values: None, m_description: None, source_location: todo!("derive property at Kotlin line 292"), applied_directives: todo!("derive property at Kotlin line 293"), extensions: todo!("derive property at Kotlin line 294"), values: todo!("derive property at Kotlin line 295"), description: todo!("derive property at Kotlin line 296") }
    }

    pub fn populate(&self, extensions: Vec<Extension<Enum, EnumValue>>, description: Option<String>) {
        todo!("translate CallExpression at Kotlin line 302");
        todo!("translate CallExpression at Kotlin line 303");
        self.m_extensions = extensions;
        self.m_applied_directives = extensions.todo!("translate CallExpression at Kotlin line 305");
        self.m_values = extensions.todo!("translate CallExpression at Kotlin line 306");
        self.m_description = description;
    }

    pub fn value(&self, name: String) -> Inferred { self.values.todo!("translate CallExpression at Kotlin line 310") }
}

pub struct SchemaWithData_Union {
    pub containing_schema: SchemaWithData,
    pub name: String,
    pub holder: HMap,
    m_applied_directives: Option<Vec<AppliedDirective<KotlinAny>>>,
    m_extensions: Option<Vec<Extension<Union, Object>>>,
    m_possible_object_types: Option<HashSet<Object>>,
    m_description: Option<String>,
    pub source_location: Option<SourceLocation>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub extensions: Vec<Extension<Union, Object>>,
    pub possible_object_types: HashSet<Object>,
    pub description: Option<String>,
}

impl SchemaWithData_Union {
    pub fn new(containing_schema: SchemaWithData, name: String, holder: HMap) -> Self {
        Self { containing_schema, name, holder, m_applied_directives: None, m_extensions: None, m_possible_object_types: None, m_description: None, source_location: todo!("derive property at Kotlin line 323"), applied_directives: todo!("derive property at Kotlin line 324"), extensions: todo!("derive property at Kotlin line 325"), possible_object_types: todo!("derive property at Kotlin line 326"), description: todo!("derive property at Kotlin line 327") }
    }

    pub fn populate(&self, extensions: Vec<Extension<Union, Object>>, description: Option<String>) {
        todo!("translate CallExpression at Kotlin line 333");
        todo!("translate CallExpression at Kotlin line 334");
        todo!("translate ForExpression at Kotlin line 337");
        self.m_extensions = extensions;
        self.m_applied_directives = extensions.todo!("translate CallExpression at Kotlin line 350");
        self.m_possible_object_types = extensions.todo!("translate CallExpression at Kotlin line 351").to_set();
        self.m_description = description;
    }
}

pub trait SchemaWithData_Record {
    fn fields(&self) -> Vec<Field>;
    fn field(&self, name: String) -> Option<Field> { self.fields.todo!("translate CallExpression at Kotlin line 363") }
    fn field(&self, path: Vec<String>) -> Field { ViaductSchema::field(self, path) }
}

pub struct SchemaWithData_OutputRecord {
    pub containing_schema: SchemaWithData,
    pub extensions: Vec<ExtensionWithSupers<OutputRecord, Field>>,
    pub supers: Vec<Interface>,
}

impl SchemaWithData_OutputRecord {
    pub fn new(containing_schema: SchemaWithData) -> Self {
        Self { containing_schema, extensions: todo!("derive property at Kotlin line 371"), supers: todo!("derive property at Kotlin line 372") }
    }
}

pub struct SchemaWithData_Interface {
    pub containing_schema: SchemaWithData,
    pub name: String,
    pub holder: HMap,
    m_applied_directives: Option<Vec<AppliedDirective<KotlinAny>>>,
    m_extensions: Option<Vec<ExtensionWithSupers<Interface, Field>>>,
    m_fields: Option<Vec<Field>>,
    m_supers: Option<Vec<Interface>>,
    m_possible_object_types: Option<HashSet<Object>>,
    m_description: Option<String>,
    pub source_location: Option<SourceLocation>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub extensions: Vec<ExtensionWithSupers<Interface, Field>>,
    pub fields: Vec<Field>,
    pub supers: Vec<Interface>,
    pub possible_object_types: HashSet<Object>,
    pub description: Option<String>,
}

impl SchemaWithData_Interface {
    pub fn new(containing_schema: SchemaWithData, name: String, holder: HMap) -> Self {
        Self { containing_schema, name, holder, m_applied_directives: None, m_extensions: None, m_fields: None, m_supers: None, m_possible_object_types: None, m_description: None, source_location: todo!("derive property at Kotlin line 387"), applied_directives: todo!("derive property at Kotlin line 388"), extensions: todo!("derive property at Kotlin line 389"), fields: todo!("derive property at Kotlin line 390"), supers: todo!("derive property at Kotlin line 391"), possible_object_types: todo!("derive property at Kotlin line 392"), description: todo!("derive property at Kotlin line 393") }
    }

    pub fn populate(&self, extensions: Vec<ExtensionWithSupers<Interface, Field>>, possible_object_types: HashSet<Object>, description: Option<String>) {
        todo!("translate CallExpression at Kotlin line 400");
        todo!("translate CallExpression at Kotlin line 401");
        todo!("translate AnnotatedExpression at Kotlin line 404");
        self.m_extensions = extensions;
        self.m_applied_directives = extensions.todo!("translate CallExpression at Kotlin line 415");
        self.m_fields = extensions.todo!("translate CallExpression at Kotlin line 416");
        todo!("translate AnnotatedExpression at Kotlin line 417");
        self.m_possible_object_types = possible_object_types;
        self.m_description = description;
    }
}

pub struct SchemaWithData_Input {
    pub containing_schema: SchemaWithData,
    pub name: String,
    pub holder: HMap,
    m_applied_directives: Option<Vec<AppliedDirective<KotlinAny>>>,
    m_extensions: Option<Vec<Extension<Input, Field>>>,
    m_fields: Option<Vec<Field>>,
    m_description: Option<String>,
    pub source_location: Option<SourceLocation>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub extensions: Vec<Extension<Input, Field>>,
    pub fields: Vec<Field>,
    pub description: Option<String>,
}

impl SchemaWithData_Input {
    pub fn new(containing_schema: SchemaWithData, name: String, holder: HMap) -> Self {
        Self { containing_schema, name, holder, m_applied_directives: None, m_extensions: None, m_fields: None, m_description: None, source_location: todo!("derive property at Kotlin line 434"), applied_directives: todo!("derive property at Kotlin line 435"), extensions: todo!("derive property at Kotlin line 436"), fields: todo!("derive property at Kotlin line 437"), description: todo!("derive property at Kotlin line 438") }
    }

    pub fn populate(&self, extensions: Vec<Extension<Input, Field>>, description: Option<String>) {
        todo!("translate CallExpression at Kotlin line 444");
        todo!("translate CallExpression at Kotlin line 445");
        self.m_extensions = extensions;
        self.m_applied_directives = extensions.todo!("translate CallExpression at Kotlin line 447");
        self.m_fields = extensions.todo!("translate CallExpression at Kotlin line 448");
        self.m_description = description;
    }
}

pub struct SchemaWithData_Object {
    pub containing_schema: SchemaWithData,
    pub name: String,
    pub holder: HMap,
    pub possible_object_types: Inferred,
    m_applied_directives: Option<Vec<AppliedDirective<KotlinAny>>>,
    m_extensions: Option<Vec<ExtensionWithSupers<Object, ObjectField>>>,
    m_fields: Option<Vec<ObjectField>>,
    m_supers: Option<Vec<Interface>>,
    m_unions: Option<Vec<Union>>,
    m_description: Option<String>,
    pub source_location: Option<SourceLocation>,
    pub applied_directives: Vec<AppliedDirective<KotlinAny>>,
    pub extensions: Vec<ExtensionWithSupers<Object, ObjectField>>,
    pub fields: Vec<ObjectField>,
    pub supers: Vec<Interface>,
    pub unions: Vec<Union>,
    pub description: Option<String>,
}

impl SchemaWithData_Object {
    pub fn new(containing_schema: SchemaWithData, name: String, holder: HMap) -> Self {
        Self { containing_schema, name, holder, possible_object_types: set_of(self), m_applied_directives: None, m_extensions: None, m_fields: None, m_supers: None, m_unions: None, m_description: None, source_location: todo!("derive property at Kotlin line 467"), applied_directives: todo!("derive property at Kotlin line 468"), extensions: todo!("derive property at Kotlin line 469"), fields: todo!("derive property at Kotlin line 470"), supers: todo!("derive property at Kotlin line 471"), unions: todo!("derive property at Kotlin line 472"), description: todo!("derive property at Kotlin line 473") }
    }

    pub fn field(&self, name: String) -> Option<ObjectField> { self.fields.todo!("translate CallExpression at Kotlin line 475") }

    pub fn populate(&self, extensions: Vec<ExtensionWithSupers<Object, ObjectField>>, unions: Vec<Union>, description: Option<String>) {
        todo!("translate CallExpression at Kotlin line 482");
        todo!("translate CallExpression at Kotlin line 483");
        todo!("translate ForExpression at Kotlin line 486");
        self.m_extensions = extensions;
        self.m_applied_directives = extensions.todo!("translate CallExpression at Kotlin line 499");
        self.m_fields = extensions.todo!("translate CallExpression at Kotlin line 500");
        todo!("translate AnnotatedExpression at Kotlin line 501");
        self.m_unions = unions;
        self.m_description = description;
    }
}

// Kotlin line 509
fn guarded_get<T>(receiver: SchemaWithData, v: Option<T>) -> T { todo!("translate CallExpression at Kotlin line 511") }

// Kotlin line 513
fn guarded_get_nullable<T>(receiver: SchemaWithData, v: Option<T>, sentinel: Option<KotlinAny>) -> Option<T> {
    todo!("translate CallExpression at Kotlin line 518");
    return v;
}

// Kotlin line 522
fn guarded_get<T>(receiver: TopLevelDef, v: Option<T>) -> T { todo!("translate CallExpression at Kotlin line 523") }

// Kotlin line 525
fn guarded_get_nullable<T>(receiver: TopLevelDef, v: Option<T>, sentinel: Option<KotlinAny>) -> Option<T> {
    todo!("translate CallExpression at Kotlin line 530");
    return v;
}
