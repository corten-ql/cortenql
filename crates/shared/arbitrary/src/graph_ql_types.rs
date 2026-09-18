// Draft only. Source core/shared/arbitrary/src/main/kotlin/viaduct/arbitrary/graphql/GraphQLTypes.kt
use std::collections::{HashMap, HashSet};
use crate::config::CompoundingWeight;
use crate::config::Config;
use crate::config::ConfigKey;
use crate::arb_ext::arb_subset;
use crate::arb_ext::as_sequence;
use crate::random_source_ext::sample_weight;

// Kotlin line 44
#[derive(Debug, Clone, PartialEq)]
pub struct GraphQLTypes {
    pub interfaces: HashMap<String, GraphQLInterfaceType>,
    pub objects: HashMap<String, GraphQLObjectType>,
    pub inputs: HashMap<String, GraphQLInputObjectType>,
    pub unions: HashMap<String, GraphQLUnionType>,
    pub scalars: HashMap<String, GraphQLScalarType>,
    pub enums: HashMap<String, GraphQLEnumType>,
    pub directives: HashMap<String, GraphQLDirective>,
    pub names: HashSet<String>,
}

impl GraphQLTypes {
    pub fn new(interfaces: HashMap<String, GraphQLInterfaceType>, objects: HashMap<String, GraphQLObjectType>, inputs: HashMap<String, GraphQLInputObjectType>, unions: HashMap<String, GraphQLUnionType>, scalars: HashMap<String, GraphQLScalarType>, enums: HashMap<String, GraphQLEnumType>, directives: HashMap<String, GraphQLDirective>) -> Self {
        Self { interfaces, objects, inputs, unions, scalars, enums, directives, names: todo!("derive property at Kotlin line 54") }
    }

    pub fn resolve(&self, ref_: GraphQLTypeReference) -> Option<GraphQLUnmodifiedType> {
        ref_.name.todo!("translate CallExpression at Kotlin line 68");
    }

    pub fn plus(&self, directive: GraphQLDirective) -> GraphQLTypes { copy(self.directives + (todo!("translate BinaryExpression at Kotlin line 76"))) }

    pub fn plus(&self, iface: GraphQLInterfaceType) -> GraphQLTypes { copy(self.interfaces + (todo!("translate BinaryExpression at Kotlin line 78"))) }
}

pub struct GraphQLTypes_Companion {
    pub empty: GraphQLTypes,
}

impl GraphQLTypes_Companion {
    pub fn new() -> Self {
        Self { empty: GraphQLTypes::new(HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new(), HashMap::new()) }
    }
}

// Kotlin line 93
pub fn graph_ql_types(receiver: Companion, cfg: Config) -> Arb<GraphQLTypes> { Arb::graph_ql_names(cfg)::todo!("translate CallExpression at Kotlin line 97") }

// Kotlin line 101
pub fn graph_ql_types(receiver: Companion, names: GraphQLNames, cfg: Config) -> Arb<GraphQLTypes> { todo!("translate CallExpression at Kotlin line 106") }

// Kotlin line 110
pub struct GraphQLTypesGen {
    cfg: Config,
    names: GraphQLNames,
    rs: RandomSource,
    canonical_field_names: Inferred,
}

impl GraphQLTypesGen {
    pub fn new(cfg: Config, names: GraphQLNames, rs: RandomSource) -> Self {
        Self { cfg, names, rs, canonical_field_names: HashMap::new() }
    }

    fn sample_weight(&self, key: ConfigKey<f64>) -> bool { self.rs.sample_weight(self.cfg[key]) }

    fn sample_weight(&self, key: ConfigKey<CompoundingWeight>) -> bool { self.rs.sample_weight(self.cfg[key].weight) }

    fn canonical_field_name(&self, name: String) -> String { self.canonical_field_names.todo!("translate CallExpression at Kotlin line 130") }

    fn gen_field_name(&self) -> String { canonical_field_name(Arb::graph_ql_field_name(self.cfg)::next(self.rs)) }

    pub fn gen_(&self) -> GraphQLTypes { Arb::of(self.cfg[IncludeTypes])::with_scalars()::with_enums()::with_inputs()::with_directives()::with_interfaces()::with_objects()::with_unions()::finalize()::next(self.rs) }

    pub fn gen_description(&self) -> String { Arb::graph_ql_description(self.cfg)::next(self.rs) }

    fn with_directives(&self) -> Arb<GraphQLTypes> { todo!("translate CallExpression at Kotlin line 150") }

    fn gen_directives(&self) -> Vec<GraphQLDirective> {
        let valid_locations = DirectiveLocation::values()::to_set()::arb_subset(1 ..= DirectiveLocation::values().len());
        return self.names.directives.todo!("translate CallExpression at Kotlin line 162");
    }

    fn with_scalars(&self) -> Arb<GraphQLTypes> { todo!("translate CallExpression at Kotlin line 181") }

    fn gen_scalars(&self) -> Vec<GraphQLScalarType> { self.names.scalars.todo!("translate CallExpression at Kotlin line 186") }

    pub fn decorate(&self, t: GraphQLType, allow_non_nullable: bool) -> GraphQLType {
        todo!("translate NamedFunction at Kotlin line 207");
        return wrap(t, self.cfg[ListTypeWeight].max);
    }

    fn gen_output_type_ref(&self) -> GraphQLOutputType { Arb::element(self.names.interfaces + self.names.scalars + self.names.unions + self.names.objects + self.names.enums)::map(todo!("translate CallableReferenceExpression at Kotlin line 229"))::todo!("translate CallExpression at Kotlin line 230")::next(self.rs) }

    fn gen_input_type_descriptor(&self, allow_non_nullable: bool) -> Arb<InputTypeDescriptor> {
        let name_pools = set_of(TypeType::scalar, TypeType::input, TypeType::enum_).todo!("translate CallExpression at Kotlin line 261");
        return Arb::element(name_pools)::todo!("translate CallExpression at Kotlin line 269")::todo!("translate CallExpression at Kotlin line 271");
    }

    fn with_interfaces(&self) -> Arb<GraphQLTypes> { todo!("translate CallExpression at Kotlin line 281") }

    fn gen_interfaces(&self) -> HashMap<String, GraphQLInterfaceType> {
        let depths = HashMap::new();
        let max_parent_depth = self.cfg[MaxInterfaceNestingDepth] - 1;
        return self.names.interfaces.todo!("translate CallExpression at Kotlin line 292");
    }

    fn gen_implements(&self, pool: HashMap<String, GraphQLInterfaceType>, weight_key: ConfigKey<CompoundingWeight>) -> HashSet<GraphQLInterfaceType> {
        todo!("translate NamedFunction at Kotlin line 316");
        todo!("translate NamedFunction at Kotlin line 332");
        return loop_(HashSet::new(), self.cfg[weight_key].max, pool).todo!("translate CallExpression at Kotlin line 350").todo!("translate CallExpression at Kotlin line 353");
    }

    fn gen_arguments(&self, key: ConfigKey<CompoundingWeight>) -> Vec<GraphQLArgument> {
        todo!("translate NamedFunction at Kotlin line 360");
        return loop_(HashMap::new());
    }

    fn with_objects(&self) -> Arb<GraphQLTypes> { todo!("translate CallExpression at Kotlin line 379") }

    fn gen_objects(&self, types: GraphQLTypes) -> Vec<GraphQLObjectType> { self.names.objects.todo!("translate CallExpression at Kotlin line 384") }

    fn gen_object(&self, name: String, implements: HashSet<GraphQLInterfaceType>) -> GraphQLObjectType {
        let interface_fields = implements.todo!("translate CallExpression at Kotlin line 396");
        let all_fields = (interface_fields + gen_fields(ObjectTypeSize)).todo!("translate CallExpression at Kotlin line 398");
        return GraphQLObjectType::new_object()::name(name)::replace_interfaces(implements.to_list())::description(gen_description())::fields(all_fields)::build();
    }

    fn gen_fields(&self, size_key: ConfigKey<IntRange>) -> Vec<GraphQLFieldDefinition> { Arb::int(self.cfg[size_key])::todo!("translate CallExpression at Kotlin line 412")::next(self.rs) }

    fn gen_field(&self) -> GraphQLFieldDefinition { GraphQLFieldDefinition::new_field_definition()::name(gen_field_name())::description(gen_description())::arguments(gen_arguments(FieldArgumentWeight))::type_(gen_output_type_ref())::build() }

    fn with_inputs(&self) -> Arb<GraphQLTypes> { todo!("translate CallExpression at Kotlin line 426") }

    fn gen_input_fields(&self, host_type: String, is_one_of: bool, key: ConfigKey<IntRange>) -> Vec<GraphQLInputObjectField> {
        let field_count = Arb::int(self.cfg[key])::next(self.rs);
        let fields = gen_input_type_descriptor(!is_one_of).as_sequence(self.rs).take(field_count * 100).todo!("translate CallExpression at Kotlin line 509").take(field_count).to_list().todo!("translate CallExpression at Kotlin line 518").todo!("translate CallExpression at Kotlin line 526");
        return fields.todo!("translate CallExpression at Kotlin line 528");
    }

    fn gen_escape_input_field(&self) -> GraphQLInputObjectField {
        let escape_field_name = canonical_field_name(Arb::graph_ql_field_name(self.cfg)::todo!("translate CallExpression at Kotlin line 535")::next(self.rs));
        return GraphQLInputObjectField::new_input_object_field()::name(escape_field_name)::type_(Scalars::graph_ql_int)::build();
    }

    fn is_inhabited_field(&self, host_type_name: String, field: GraphQLInputObjectField) -> bool {
        if todo!("translate IsExpression at Kotlin line 552") { return true };
        let field_type_name = GraphQLTypeUtil::unwrap_all_as(field.type_)::name;
        if todo!("translate BinaryExpression at Kotlin line 556") || todo!("translate BinaryExpression at Kotlin line 556") { return true };
        return field_type_name.compare_to(host_type_name) < 0;
    }

    fn with_unions(&self) -> Arb<GraphQLTypes> { todo!("translate CallExpression at Kotlin line 566") }

    fn finalize(&self) -> Arb<GraphQLTypes> { if self.cfg[GenInterfaceStubsIfNeeded] {
        map(todo!("translate CallableReferenceExpression at Kotlin line 572"));
    } else {
        self;
    } }

    fn add_missing_impls(&self, types: GraphQLTypes) -> GraphQLTypes {
        todo!("translate NamedFunction at Kotlin line 578");
        let unimplemented = loop_(types.interfaces.keys, types.objects.values.to_list());
        let new_objects = unimplemented.todo!("translate CallExpression at Kotlin line 596");
        return types.copy(types.objects + new_objects.todo!("translate CallExpression at Kotlin line 604"));
    }

    fn gen_unions(&self) -> Vec<GraphQLUnionType> {
        if self.names.unions.is_empty() || self.names.objects.is_empty() {
            return vec![];
        };
        let arb_members = Arb::list(Arb::element(self.names.objects), IntRange::new(min(self.names.objects.len(), self.cfg[UnionTypeSize].first), min(self.names.objects.len(), self.cfg[UnionTypeSize].last)))::todo!("translate CallExpression at Kotlin line 625");
        return self.names.unions.todo!("translate CallExpression at Kotlin line 627");
    }

    fn gen_enum_values(&self) -> Vec<GraphQLEnumValueDefinition> { Arb::list(Arb::graph_ql_enum_value_name(self.cfg), self.cfg[EnumTypeSize])::todo!("translate CallExpression at Kotlin line 648")::next(self.rs) }

    fn with_enums(&self) -> Arb<GraphQLTypes> { todo!("translate CallExpression at Kotlin line 659") }

    fn gen_enums(&self) -> Vec<GraphQLEnumType> { self.names.enums.todo!("translate CallExpression at Kotlin line 664") }
}

pub struct GraphQLTypesGen_InputTypeDescriptor {
    pub underlying_type_name: String,
    pub underlying_type_type: TypeType,
    pub type_: GraphQLInputType,
    pub used_non_nullably: bool,
}

impl GraphQLTypesGen_InputTypeDescriptor {
    pub fn new(underlying_type_name: String, underlying_type_type: TypeType, type_: GraphQLInputType) -> Self {
        Self { underlying_type_name, underlying_type_type, type_, used_non_nullably: todo!("derive property at Kotlin line 243") }
    }
}
