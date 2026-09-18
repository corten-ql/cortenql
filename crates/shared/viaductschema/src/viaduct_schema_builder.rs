// Draft only. Source core/shared/viaductschema/src/main/kotlin/viaduct/graphql/schema/builder/ViaductSchemaBuilder.kt
use std::collections::{HashMap, HashSet};
use crate::invariants::SchemaInvariantOptions;
use crate::schema_with_data::SchemaWithData;
use crate::viaduct_schema::ViaductSchema;
use crate::invariants::check_viaduct_schema_invariants;
use vd_shared_invariants::failure_collector::FailureCollector;

// Kotlin line 9
pub struct ViaductSchemaBuilder {
    pub query_type_name: Option<String>,
    pub mutation_type_name: Option<String>,
    pub subscription_type_name: Option<String>,
    pub no_standard_defs: bool,
    definitions: Inferred,
    built: bool,
}

impl ViaductSchemaBuilder {
    pub fn new(query_type_name: Option<String>, mutation_type_name: Option<String>, subscription_type_name: Option<String>, no_standard_defs: bool) -> Self {
        Self { query_type_name, mutation_type_name, subscription_type_name, no_standard_defs, definitions: vec![], built: false }
    }

    pub fn add_definition(&self, definition: DefinitionBuilder) -> ViaductSchemaBuilder { todo!("translate CallExpression at Kotlin line 34") }

    pub fn build(&self) -> ViaductSchema {
        todo!("translate CallExpression at Kotlin line 45");
        self.built = true;
        let schema = ViaductSchemaBuilderDecoder::new(self.definitions, self.query_type_name, self.mutation_type_name, self.subscription_type_name)::build();
        let check = FailureCollector::new();
        check_viaduct_schema_invariants(schema, check, SchemaInvariantOptions::allow_empty_types);
        check.assert_empty_multiline("ViaductSchemaBuilder produced an invalid schema:\n".to_owned());
        return schema;
    }
}

pub struct ViaductSchemaBuilder_Companion {

}

impl ViaductSchemaBuilder_Companion {
    pub fn new() -> Self {
        Self {  }
    }

    pub fn filtered_copy(&self, source: ViaductSchema, filter: ViaductSchemaBuilderFilter) -> ViaductSchemaBuilder { ViaductSchemaBuilderFilteredCopy::new(source, filter)::copy() }
}

// Kotlin line 75
pub struct ViaductSchemaBuilderDecoder {
    pub definitions: Vec<DefinitionBuilder>,
    query_type_name: Option<String>,
    mutation_type_name: Option<String>,
    subscription_type_name: Option<String>,
    schema: Inferred,
    type_builders: Inferred,
    extension_builders: Inferred,
    directive_builders: Inferred,
    types: HashMap<String, TypeDef>,
    directives: HashMap<String, Directive>,
    possible_objects_by_interface: HashMap<String, HashSet<Object>>,
    unions_by_member: HashMap<String, Vec<Union>>,
}

impl ViaductSchemaBuilderDecoder {
    pub fn new(definitions: Vec<DefinitionBuilder>, query_type_name: Option<String>, mutation_type_name: Option<String>, subscription_type_name: Option<String>) -> Self {
        Self { definitions, query_type_name, mutation_type_name, subscription_type_name, schema: SchemaWithData::new(), type_builders: linked_map_of(), extension_builders: linked_map_of(), directive_builders: linked_map_of(), types: todo!("derive property at Kotlin line 86"), directives: todo!("derive property at Kotlin line 87"), possible_objects_by_interface: todo!("derive property at Kotlin line 89"), unions_by_member: todo!("derive property at Kotlin line 91") }
    }

    pub fn build(&self) -> ViaductSchema {
        self.types = self.type_builders.todo!("translate CallExpression at Kotlin line 117");
        self.directives = self.directive_builders.todo!("translate CallExpression at Kotlin line 118");
        self.possible_objects_by_interface = index_possible_objects_by_interface();
        self.unions_by_member = index_unions_by_member();
        self.directive_builders.values.for_each(todo!("translate CallableReferenceExpression at Kotlin line 124"));
        self.type_builders.values.for_each(todo!("translate CallableReferenceExpression at Kotlin line 125"));
        self.schema.populate(self.directives, self.types, root_type(self.query_type_name, "query".to_owned()), root_type(self.mutation_type_name, "mutation".to_owned()), root_type(self.subscription_type_name, "subscription".to_owned()));
        return self.schema;
    }

    fn create_type_shell(&self, builder: DefinitionBuilder) -> TypeDef { todo!("translate WhenExpression at Kotlin line 138") }

    fn populate_type(&self, builder: DefinitionBuilder) {
        todo!("translate WhenExpression at Kotlin line 149");
    }

    fn populate_directive(&self, builder: DirectiveBuilder) {
        let directive = self.directives.get_value(builder.name);
        let args = todo!("translate CallExpression at Kotlin line 162").todo!("translate CallExpression at Kotlin line 162");
        directive.populate(builder.repeatable, builder.locations, builder.state.source_location, args, builder.state.description);
    }

    fn populate_scalar(&self, builder: ScalarTypeBuilder) {
        let scalar = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 184");
        let extensions = todo!("translate CallExpression at Kotlin line 186");
        scalar.populate(extensions, builder.state.description);
    }

    fn populate_enum(&self, builder: EnumTypeBuilder) {
        let enum_ = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 212");
        let extension_builders = extensions(builder.name);
        let values = todo!("translate CallExpression at Kotlin line 214");
        let extensions = todo!("translate CallExpression at Kotlin line 216");
        enum_.populate(extensions, builder.state.description);
    }

    fn enum_extension(&self, enum_: Enum, values: Vec<EnumValueBuilder>, is_base: bool, builder: DefinitionBuilder) -> Extension<Enum, EnumValue> { ViaductSchema::extension::of(enum_, todo!("translate LambdaExpression at Kotlin line 233"), is_base, build_applied_directives(builder.state.applied_directives), builder.state.source_location) }

    fn populate_union(&self, builder: UnionTypeBuilder) {
        let union = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 250");
        let extension_builders = extensions(builder.name);
        let members = todo!("translate CallExpression at Kotlin line 252");
        let extensions = todo!("translate CallExpression at Kotlin line 254");
        union.populate(extensions, builder.state.description);
    }

    fn union_extension(&self, union: Union, member_names: Vec<String>, is_base: bool, builder: DefinitionBuilder) -> Extension<Union, Object> { ViaductSchema::extension::of(union, todo!("translate LambdaExpression at Kotlin line 271"), is_base, build_applied_directives(builder.state.applied_directives), builder.state.source_location) }

    fn populate_interface(&self, builder: InterfaceTypeBuilder) {
        let interface_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 282");
        let extension_builders = extensions(builder.name);
        let fields = todo!("translate CallExpression at Kotlin line 284");
        let interfaces = todo!("translate CallExpression at Kotlin line 285");
        let extensions = todo!("translate CallExpression at Kotlin line 287");
        let possible_objects = self.possible_objects_by_interface[builder.name].or_empty();
        interface_def.populate(extensions, possible_objects, builder.state.description);
    }

    fn interface_extension(&self, interface_def: Interface, fields: Vec<OutputFieldBuilder>, interface_names: Vec<String>, is_base: bool, builder: DefinitionBuilder) -> ExtensionWithSupers<Interface, Field> { ViaductSchema::extension_with_supers::of(interface_def, todo!("translate LambdaExpression at Kotlin line 314"), is_base, build_applied_directives(builder.state.applied_directives), last_unique(interface_names).todo!("translate CallExpression at Kotlin line 319"), builder.state.source_location) }

    fn populate_object(&self, builder: ObjectTypeBuilder) {
        let object_def = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 324");
        let extension_builders = extensions(builder.name);
        let fields = todo!("translate CallExpression at Kotlin line 326");
        let interfaces = todo!("translate CallExpression at Kotlin line 327");
        let extensions = todo!("translate CallExpression at Kotlin line 329");
        let unions = self.unions_by_member[builder.name].or_empty();
        object_def.populate(extensions, unions, builder.state.description);
    }

    fn object_extension(&self, object_def: Object, fields: Vec<OutputFieldBuilder>, interface_names: Vec<String>, is_base: bool, builder: DefinitionBuilder) -> ExtensionWithSupers<Object, ObjectField> { ViaductSchema::extension_with_supers::of(object_def, todo!("translate LambdaExpression at Kotlin line 356"), is_base, build_applied_directives(builder.state.applied_directives), last_unique(interface_names).todo!("translate CallExpression at Kotlin line 361"), builder.state.source_location) }

    fn populate_input(&self, builder: InputObjectTypeBuilder) {
        let input = todo!("translate BinaryExpressionWithTypeRHS at Kotlin line 366");
        let extension_builders = extensions(builder.name);
        let fields = todo!("translate CallExpression at Kotlin line 368");
        let extensions = todo!("translate CallExpression at Kotlin line 370");
        input.populate(extensions, builder.state.description);
    }

    fn input_extension(&self, input: Input, fields: Vec<InputFieldBuilder>, is_base: bool, builder: DefinitionBuilder) -> Extension<Input, Field> { ViaductSchema::extension::of(input, todo!("translate LambdaExpression at Kotlin line 387"), is_base, build_applied_directives(builder.state.applied_directives), builder.state.source_location) }

    fn build_output_field(&self, containing_extension: Extension<Interface, Field>, builder: OutputFieldBuilder) -> Field { SchemaWithData::Field::new(containing_extension, builder.name, builder.type_.resolve(self.types), build_applied_directives(builder.state.applied_directives), false, None, builder.state.build_holder(), builder.state.description, todo!("translate LambdaExpression at Kotlin line 419")) }

    fn build_object_field(&self, containing_extension: ExtensionWithSupers<Object, ObjectField>, builder: OutputFieldBuilder) -> ObjectField { SchemaWithData::ObjectField::new(containing_extension, builder.name, builder.type_.resolve(self.types), build_applied_directives(builder.state.applied_directives), false, None, builder.state.build_holder(), builder.state.description, todo!("translate LambdaExpression at Kotlin line 435")) }

    fn build_field_arguments(&self, field: Field, builders: Vec<ArgumentBuilder>) -> Vec<FieldArg> { todo!("translate CallExpression at Kotlin line 442").todo!("translate CallExpression at Kotlin line 442") }

    fn build_applied_directives(&self, builders: Vec<AppliedDirectiveBuilder>) -> Vec<AppliedDirective<KotlinAny>> { builders.todo!("translate CallExpression at Kotlin line 456") }

    fn index_possible_objects_by_interface(&self) -> HashMap<String, HashSet<Object>> {
        let index = HashMap::new();
        self.type_builders.values.filter_is_instance().todo!("translate CallExpression at Kotlin line 484");
        return index;
    }

    fn index_unions_by_member(&self) -> HashMap<String, Vec<Union>> {
        let index = HashMap::new();
        self.type_builders.values.filter_is_instance().todo!("translate CallExpression at Kotlin line 493");
        return index;
    }

    fn object_interfaces(&self, builder: ObjectTypeBuilder) -> Vec<String> { builder.interfaces + extensions(builder.name).todo!("translate CallExpression at Kotlin line 502") }

    fn union_members(&self, builder: UnionTypeBuilder) -> Vec<String> { builder.members + extensions(builder.name).todo!("translate CallExpression at Kotlin line 506") }

    fn root_type(&self, name: Option<String>, operation: String) -> Option<Object> {
        if name == None {
            return None;
        };
        let type_ = todo!("translate CallExpression at Kotlin line 515");
        todo!("translate CallExpression at Kotlin line 518");
        return type_;
    }

    fn require_type<T>(&self, name: String, reference: String) -> T {
        let type_ = todo!("translate CallExpression at Kotlin line 528");
        todo!("translate CallExpression at Kotlin line 531");
        return type_;
    }

    fn extensions<T>(&self, name: String) -> Vec<T> { self.extension_builders[name].or_empty().filter_is_instance() }

    fn validate_extensions(&self) {
        self.extension_builders.todo!("translate CallExpression at Kotlin line 540");
    }
}

// Kotlin line 563
fn last_by_name<T>(values: Vec<T>, name: Box<dyn Fn(T) -> String>) -> Inferred { values.as_reversed().distinct_by(name).as_reversed() }

// Kotlin line 571
fn retain_last_by_name<T>(groups: Vec<Vec<T>>, name: Box<dyn Fn(T) -> String>) -> Vec<Vec<T>> {
    let seen = HashSet::new();
    return groups.as_reversed().todo!("translate CallExpression at Kotlin line 578").as_reversed();
}

// Kotlin line 586
fn last_unique(values: Vec<String>) -> Vec<String> { values.as_reversed().distinct().as_reversed() }

// Kotlin line 592
fn standard_definitions() -> Vec<DefinitionBuilder> { vec![ScalarTypeBuilder::new("Int".to_owned()), ScalarTypeBuilder::new("Float".to_owned()), ScalarTypeBuilder::new("String".to_owned()), ScalarTypeBuilder::new("Boolean".to_owned()), ScalarTypeBuilder::new("ID".to_owned()), DirectiveBuilder::new("include".to_owned())::add_argument(ArgumentBuilder::new("if".to_owned(), TypeExprBuilder::new("Boolean".to_owned(), false)))::add_location(ViaductSchema::directive::location::field)::add_location(ViaductSchema::directive::location::fragment_spread)::add_location(ViaductSchema::directive::location::inline_fragment), DirectiveBuilder::new("skip".to_owned())::add_argument(ArgumentBuilder::new("if".to_owned(), TypeExprBuilder::new("Boolean".to_owned(), false)))::add_location(ViaductSchema::directive::location::field)::add_location(ViaductSchema::directive::location::fragment_spread)::add_location(ViaductSchema::directive::location::inline_fragment), DirectiveBuilder::new("defer".to_owned())::add_argument(ArgumentBuilder::new("if".to_owned(), TypeExprBuilder::new("Boolean".to_owned(), false))::default_value(ViaductSchema::true_))::add_argument(ArgumentBuilder::new("label".to_owned(), TypeExprBuilder::new("String".to_owned())))::add_location(ViaductSchema::directive::location::fragment_spread)::add_location(ViaductSchema::directive::location::inline_fragment), DirectiveBuilder::new("deprecated".to_owned())::add_argument(ArgumentBuilder::new("reason".to_owned(), TypeExprBuilder::new("String".to_owned(), false))::default_value(ViaductSchema::string_literal::of("No longer supported".to_owned())))::add_location(ViaductSchema::directive::location::field_definition)::add_location(ViaductSchema::directive::location::argument_definition)::add_location(ViaductSchema::directive::location::input_field_definition)::add_location(ViaductSchema::directive::location::enum_value), DirectiveBuilder::new("specifiedBy".to_owned())::add_argument(ArgumentBuilder::new("url".to_owned(), TypeExprBuilder::new("String".to_owned(), false)))::add_location(ViaductSchema::directive::location::scalar), DirectiveBuilder::new("oneOf".to_owned())::description("Indicates an Input Object is a OneOf Input Object.".to_owned())::add_location(ViaductSchema::directive::location::input_object)] }
