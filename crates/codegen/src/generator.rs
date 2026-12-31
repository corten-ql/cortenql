//! Writes the Rust code for a schema.
//!
//! For each type the code is a call of a macro of `cortenql_module` (`graphql_object!`, `graphql_input!`,
//! `graphql_enum!`, `graphql_abstract!`), which has what all types of that kind share, followed by what depends
//! on the fields: getters, setters of the builder, a module of field markers (`graphql_fields!`), and the trait
//! implementations that say which fields and nodes have resolvers and of which kind.
use std::collections::{BTreeMap, HashMap, HashSet};
use std::fmt::Write;

use apollo_compiler::ast::{FieldDefinition, InputValueDefinition, Type};
use apollo_compiler::parser::FileId;
use apollo_compiler::schema::{
    ComponentName, EnumType, ExtendedType, InputObjectType, InterfaceType, ObjectType, UnionType,
};
use apollo_compiler::{Name, Node};
use cortenql_graphql::graphql_schema::GraphQLSchema;

use crate::names::{enum_value_name, pascal_case, snake_case, ReservedNames};
use crate::schema_rules::{
    global_id_target, id_of, implements, is_connection, is_edge, is_node, mutation_types, path_from_query_root,
    ResolverConfig,
};

/// What the code uses of the standard library, always with the path: a type of the schema can have the same name.
const STANDARD_NAMES: [(&str, &str); 7] = [
    ("Box", "::std::boxed::Box"),
    ("Option", "::std::option::Option"),
    ("Vec", "::std::vec::Vec"),
    ("String", "::std::string::String"),
    ("Some", "::std::option::Option::Some"),
    ("None", "::std::option::Option::None"),
    ("Ok", "::std::result::Result::Ok"),
];

/// The arguments that choose a page.
const PAGE_ARGUMENTS: [&str; 4] = ["first", "after", "last", "before"];

/// The functions of the trait `ConnectionArguments`, which the arguments for a page have.
const PAGE_FUNCTIONS: [&str; 6] = [
    "check_page_size",
    "paging",
    "requires_total_count_for_offset_limit",
    "to_offset_limit",
    "to_offset_limit_with_total",
    "validate",
];

/// Where the generated code finds the API of CortenQL.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ApiPath {
    /// `::cortenql::module::api`: for services, which depend on the `cortenql` crate alone.
    Facade,
    /// `::cortenql_module`: for the tests of the framework crates, which cannot depend on `cortenql`.
    Internal,
}
impl ApiPath {
    fn text(self) -> &'static str {
        match self {
            Self::Facade => "::cortenql::module::api",
            Self::Internal => "::cortenql_module::api",
        }
    }
}

/// Generates the code for all types of a schema, as one string.
///
/// The schema must already have CortenQL's own definitions, as [`generate_from_sdl`](crate::generate_from_sdl) adds
/// them, and `check_schema` must have accepted it. So nothing here checks the schema again, and this cannot fail.
///
/// `foreign` are the files of other modules, and CortenQL's own definitions. Their fields with backing data are left
/// out, since only the module that declares such a field has its Rust type. A module cannot have access checks for them.
pub(crate) fn generate_with(schema: &GraphQLSchema, api: ApiPath, foreign: HashSet<FileId>) -> String {
    let query = schema.schema_definition.query.as_ref().expect("a schema has a query type");
    let mut generator = Generator::new(schema, query, api.text(), foreign);
    for type_definition in generator.types.clone() {
        match type_definition {
            ExtendedType::Object(object) => generator.write_object(type_definition, object),
            ExtendedType::Interface(interface) => generator.write_interface(type_definition, interface),
            ExtendedType::Union(union) => generator.write_union(type_definition, union),
            ExtendedType::Enum(definition) => generator.write_enum(definition),
            ExtendedType::InputObject(input) => generator.write_input_object(input),
            ExtendedType::Scalar(_) => {}
        }
    }
    generator.code
}

/// The state while the code is written: the names that are taken, and the code so far.
///
/// Functions called `write_...` append to the code. All others only look something up.
struct Generator<'a> {
    schema: &'a GraphQLSchema,
    /// The name of the query type in the schema.
    query: &'a Name,
    /// The types to generate code for.
    types: Vec<&'a ExtendedType>,
    /// The Rust name of each of these types.
    names: HashMap<Name, String>,
    /// The Rust names of the structs for arguments, by the type and the field.
    argument_struct_names: BTreeMap<(Name, Name), String>,
    /// The Rust modules with the markers for the fields of these types and structs, by their Rust name.
    field_module_names: HashMap<String, String>,
    /// All names at the top level of the code.
    reserved_names: ReservedNames,
    /// The types whose fields run as mutations.
    mutation_types: HashSet<Name>,
    /// The files that are not of this module.
    foreign: HashSet<FileId>,
    /// The path of the API crate. Only the generator writes it, so texts of the schema are never changed.
    api: &'static str,
    /// The code so far.
    code: String,
}

/// Where a type is mentioned. The markers for fields are one module deeper.
#[derive(Clone, Copy)]
enum Place {
    TopLevel,
    FieldModule,
}

/// A field with its names and types in the code.
struct Accessor<'a> {
    /// The name in the schema.
    name: &'a Name,
    description: Option<&'a str>,
    /// The name of the getter and of the setter.
    function: String,
    /// The name of the getter that gives the failure of the field, if there was one. Empty for inputs.
    strict_function: String,
    field_type: &'a Type,
    /// The type without lists and nulls.
    base: Base,
}

/// The base type of a field.
enum Base {
    /// Is not affected by the place.
    Fixed(String),
    /// A generated type, by its Rust name.
    Generated(String),
    /// With the type of the node.
    GlobalId(String),
}

/// Appends a line to the code of a generator.
macro_rules! emit {
    ($generator:expr, $($arg:tt)*) => {
        writeln!($generator.code, $($arg)*).expect("writing to a string does not fail")
    };
}

impl<'a> Generator<'a> {
    fn new(schema: &'a GraphQLSchema, query: &'a Name, api: &'static str, foreign: HashSet<FileId>) -> Self {
        let mut types = vec![];
        for type_definition in schema.types.values() {
            // Those that start with `__` describe the schema itself, and scalars become types that Rust has already.
            if !type_definition.name().starts_with("__") && !type_definition.is_scalar() {
                types.push(type_definition);
            }
        }

        let mut reserved_names = ReservedNames::default();
        // The constant with the text of the schema, and the crates that code with `use schema::*` needs by name. The
        // module of a type called `Std` would hide `std`.
        for name in ["SDL", "cortenql", "std"] {
            reserved_names.reserve(name.into());
        }
        let rust_names = reserved_names
            .reserve_all(types.iter().map(|type_definition| type_definition.name().as_str()), pascal_case);
        let mut names = HashMap::new();
        for (type_definition, rust_name) in types.iter().zip(rust_names) {
            names.insert(type_definition.name().clone(), rust_name);
        }
        let argument_struct_names = reserve_argument_struct_names(schema, &names, &foreign, &mut reserved_names);
        let field_module_names =
            reserve_field_module_names(&types, &names, &argument_struct_names, &mut reserved_names);
        let code = "// Generated from the GraphQL schema. Do not edit.\n".to_owned();
        Self {
            schema,
            query,
            types,
            names,
            argument_struct_names,
            field_module_names,
            reserved_names,
            mutation_types: mutation_types(schema),
            foreign,
            api,
            code,
        }
    }

    /// The Rust type that `@backingData` names. A name without a path, such as `Vec`, is the one of the standard
    /// library, also if a type of the schema has the same name.
    fn backing_class(class: &str) -> String {
        let ends_name = |c: char| matches!(c, '<' | '>' | '(' | ')' | ',') || c.is_whitespace();
        let mut result = String::new();
        // Each part is a name with the character that ends it, as `Vec<` in `Vec<String>`.
        for part in class.split_inclusive(ends_name) {
            let name = part.trim_end_matches(ends_name);
            let end = &part[name.len()..];
            let standard = STANDARD_NAMES.iter().find(|(short, _)| *short == name);
            result += standard.map_or(name, |(_, path)| path);
            result += end;
        }
        result
    }

    /// The Rust text of a base type, as seen from `place`.
    fn base_text(&self, base: &Base, place: Place) -> String {
        let api = self.api;
        let prefix = match place {
            Place::TopLevel => "",
            Place::FieldModule => "super::",
        };
        match base {
            Base::Fixed(text) => text.clone(),
            Base::Generated(name) => format!("{prefix}{name}"),
            Base::GlobalId(node) => format!("{api}::global_id::GlobalId<{prefix}{node}>"),
        }
    }
    /// The Rust type of a value.
    fn type_text(&self, field_type: &Type, base: &Base, place: Place) -> String {
        let text = self.non_null_text(field_type, base, place);
        if field_type.is_non_null() {
            text
        } else {
            format!("{}<{text}>", standard_path("Option"))
        }
    }
    /// The Rust type of a value that is not null: without the outer `Option`.
    fn non_null_text(&self, field_type: &Type, base: &Base, place: Place) -> String {
        if field_type.is_list() {
            format!("{}<{}>", standard_path("Vec"), self.type_text(field_type.item_type(), base, place))
        } else {
            self.base_text(base, place)
        }
    }

    /// The Rust type for a scalar, or the generated type with that name. Unknown scalars are JSON values.
    fn scalar_or_generated(&self, field_type: &Type) -> Base {
        let api = self.api;
        let name = field_type.inner_named_type();
        if let Some(name) = self.names.get(name) {
            return Base::Generated(name.clone());
        }
        let scalar = |name: &str| format!("{api}::scalars::{name}");
        Base::Fixed(match name.as_str() {
            "Int" => "i32".into(),
            "Short" => "i16".into(),
            "Byte" => "i8".into(),
            "Long" => "i64".into(),
            "Float" => "f64".into(),
            "Boolean" => "bool".into(),
            "String" | "ID" => standard_path("String").into(),
            "Date" => scalar("NaiveDate"),
            "DateTime" => scalar("UtcDateTime"),
            "Time" => scalar("OffsetTime"),
            "BigInteger" => scalar("BigInteger"),
            "BigDecimal" => scalar("BigDecimal"),
            _ => scalar("JsonValue"),
        })
    }
    /// The base type of an output field: global IDs and backing data have their own.
    fn output_base(&self, parent: &ExtendedType, field: &FieldDefinition) -> Base {
        let name = field.ty.inner_named_type();
        if name == "BackingData" {
            return self.backing_data_base(field);
        }
        if name == "ID" {
            if let Some(target) = global_id_target(parent, field) {
                return Base::GlobalId(self.names[target].clone());
            }
        }
        self.scalar_or_generated(&field.ty)
    }
    /// The base type of a field with backing data, whose Rust type `@backingData` names.
    fn backing_data_base(&self, field: &FieldDefinition) -> Base {
        let directive = field.directives.get("backingData").expect("backing data has @backingData");
        let class = directive.specified_argument_by_name("class").and_then(|class| class.as_str());
        let class = Self::backing_class(class.expect("@backingData names a Rust type"));
        let api = self.api;
        Base::Fixed(format!("{api}::scalars::BackingData<{class}>"))
    }
    /// The base type of an argument or of a field of an input type.
    fn input_base(&self, field: &InputValueDefinition) -> Base {
        if *field.ty.inner_named_type() == "ID" {
            if let Some(target) = id_of(&field.directives) {
                return Base::GlobalId(self.names[target].clone());
            }
        }
        self.scalar_or_generated(&field.ty)
    }

    /// The fields of an output type with their Rust names, which are unique within the type.
    fn output_accessors<'f>(
        &self,
        parent: &ExtendedType,
        fields: impl IntoIterator<Item = &'f FieldDefinition>,
    ) -> Vec<Accessor<'f>> {
        let fields: Vec<_> = fields.into_iter().collect();
        let mut reserved_names = ReservedNames::default();
        let functions = reserved_names.reserve_all(fields.iter().map(|field| field.name.as_str()), snake_case);
        // After all fields, since one can be called `tryFilm`.
        let strict = |name: &str| format!("try_{}", snake_case(name));
        let strict_functions = reserved_names.reserve_all(fields.iter().map(|field| field.name.as_str()), strict);

        let mut accessors = vec![];
        for ((field, function), strict_function) in fields.into_iter().zip(functions).zip(strict_functions) {
            accessors.push(Accessor {
                name: &field.name,
                description: field.description.as_deref(),
                function,
                strict_function,
                field_type: &field.ty,
                base: self.output_base(parent, field),
            });
        }
        accessors
    }
    /// Like [`output_accessors`](Self::output_accessors), for arguments and the fields of input types. No getter gets one
    /// of the `reserved_names`.
    fn input_accessors<'f>(
        &self,
        mut reserved_names: ReservedNames,
        fields: impl IntoIterator<Item = &'f InputValueDefinition>,
    ) -> Vec<Accessor<'f>> {
        let fields: Vec<_> = fields.into_iter().collect();
        let functions = reserved_names.reserve_all(fields.iter().map(|field| field.name.as_str()), snake_case);

        let mut accessors = vec![];
        for (field, function) in fields.into_iter().zip(functions) {
            accessors.push(Accessor {
                name: &field.name,
                description: field.description.as_deref(),
                function,
                // The values of an input cannot have failed.
                strict_function: String::new(),
                field_type: &field.ty,
                base: self.input_base(field),
            });
        }
        accessors
    }

    /// Writes the description of the schema as documentation, or `fallback` if there is none.
    fn write_docs(&mut self, indent: &str, description: Option<&str>, fallback: &str) {
        let Some(description) = description.filter(|text| !text.trim().is_empty()) else {
            emit!(self, "{indent}/// {fallback}");
            return;
        };
        for line in documentation_lines(description) {
            // `cargo test` runs the code in documentation. Descriptions are not written for that, so it does not see them.
            emit!(self, "{indent}#[cfg_attr(not(doctest), doc = {line:?})]");
        }
    }

    /// An enum with its values in PascalCase.
    fn write_enum(&mut self, definition: &EnumType) {
        let api = self.api;
        emit!(self, "\n{api}::graphql_enum! {{");
        self.write_docs(
            "    ",
            definition.description.as_deref(),
            &format!("The enum `{}` of the schema.", definition.name),
        );
        emit!(self, "    pub enum {} = \"{}\" {{", self.names[&definition.name], definition.name);
        let names = definition.values.keys().map(Name::as_str);
        let names = ReservedNames::default().reserve_all(names, enum_value_name);
        for (value, name) in definition.values.values().zip(names) {
            self.write_docs("        ", value.description.as_deref(), &format!("`{}` in the schema.", value.value));
            emit!(self, "        {} = \"{}\",", name, value.value);
        }
        emit!(self, "    }}\n}}");
    }

    /// A setter on the builder for each field.
    fn write_builder_setters(&mut self, builder: &str, accessors: &[Accessor]) {
        let api = self.api;
        emit!(self, "impl {builder} {{");
        for Accessor { name, function, field_type, base, .. } in accessors {
            let rust_type = self.type_text(field_type, base, Place::TopLevel);
            let value = format!("impl {api}::output_value::IntoField<{rust_type}>");
            emit!(self, "    /// Sets the field `{name}`.");
            emit!(self, "    pub fn {function}(mut self, value: {value}) -> Self {{");
            emit!(self, "        self.0.put(\"{name}\", value.into_field());\n        self\n    }}");
        }
        emit!(self, "}}");
    }

    /// Two getters for each field: one that gives `None` for a failed field, and one that gives the failure.
    fn write_output_getters(&mut self, name: &str, base: &str, accessors: &[Accessor]) {
        let (api, none) = (self.api, standard_path("None"));
        emit!(self, "impl {name} {{");
        for Accessor { name, description, function, strict_function, field_type, base: base_type } in accessors {
            self.write_docs("    ", *description, &format!("The field `{name}`."));
            emit!(self, "    ///\n    /// `None` if the value is null or the field failed.");
            emit!(self, "    /// Fails if the field is not there, as when it was not selected.");
            let soft =
                format!("{}<{}>", standard_path("Option"), self.non_null_text(field_type, base_type, Place::TopLevel));
            let strict = self.type_text(field_type, base_type, Place::TopLevel);
            emit!(self, "    pub fn {function}(&self) -> {api}::Result<{soft}> {{");
            emit!(self, "        {base}.read(\"{name}\", {none})\n    }}");
            emit!(self, "    /// Like [`{function}`](Self::{function}), but gives the failure if there was one.");
            emit!(self, "    pub fn {strict_function}(&self) -> {api}::Result<{strict}> {{");
            emit!(self, "        {base}.try_read(\"{name}\", {none})\n    }}");
        }
        emit!(self, "}}");
    }

    /// Opens the module with the markers for the fields of a type. Gives its name, and the names of
    /// the markers.
    fn write_field_module(&mut self, parent: &str, accessors: &[Accessor], is_output: bool) -> (String, Vec<String>) {
        let api = self.api;
        let module = self.field_module_names[parent].clone();
        emit!(
            self,
            "/// Markers for the fields of [`{parent}`], which name a field in resolvers and selections.\n\
             pub mod {module} {{\n    {api}::graphql_fields! {{"
        );
        let mut reserved_names = ReservedNames::default();
        let markers = reserved_names.reserve_all(accessors.iter().map(|accessor| accessor.name.as_str()), pascal_case);
        for (Accessor { name, field_type, base, .. }, marker) in accessors.iter().zip(&markers) {
            emit!(self, "        /// The field `{name}` of [`{parent}`](super::{parent}).");
            let value = if is_output { self.marker_value(field_type, base) } else { String::new() };
            emit!(self, "        pub {marker}: super::{parent}, \"{name}\"{value};");
        }
        if is_output {
            emit!(self, "        /// The name of the object type, for selections.");
            emit!(self, "        pub {}: super::{parent}, \"__typename\";", reserved_names.reserve("Typename".into()));
        }
        emit!(self, "    }}\n}}");
        (module, markers)
    }

    /// What a marker says about the value of its field: the Rust type, and the type to select from if it has fields.
    fn marker_value(&self, field_type: &Type, base: &Base) -> String {
        let value = self.type_text(field_type, base, Place::FieldModule);
        let has_fields = match self.schema.types.get(field_type.inner_named_type()) {
            Some(type_definition) => {
                type_definition.is_object() || type_definition.is_interface() || type_definition.is_union()
            }
            None => false,
        };
        if !has_fields {
            return format!(" => {value}");
        }
        let composite = self.base_text(base, Place::FieldModule);
        format!(" => {value}, composite {composite}")
    }

    /// An implementation of a trait of `cortenql_module` with this body.
    fn write_impl(&mut self, trait_name: &str, name: &str, body: &str) {
        let api = self.api;
        let body = if body.is_empty() { "{}".to_owned() } else { format!("{{\n{body}\n}}") };
        emit!(self, "impl {api}::{trait_name} for {name} {body}");
    }

    /// An enum of the object types that implement the interface, with getters for the fields of the interface.
    fn write_interface(&mut self, type_definition: &ExtendedType, interface: &InterfaceType) {
        let fields: Vec<_> = interface.fields.values().filter(|field| is_usable(field, &self.foreign)).collect();
        let accessors = self.output_accessors(type_definition, fields.into_iter().map(|field| &***field));

        let mut members = vec![];
        for object in self.schema.types.values().filter_map(ExtendedType::as_object) {
            if implements(&object.implements_interfaces, &interface.name) {
                members.push(&object.name);
            }
        }
        self.write_abstract_type(type_definition, "interface", &members, &accessors);
    }

    /// An enum of the object types in the union. A union has no fields of its own.
    fn write_union(&mut self, type_definition: &ExtendedType, union: &UnionType) {
        let members: Vec<_> = union.members.iter().map(|member| &member.name).collect();
        self.write_abstract_type(type_definition, "union", &members, &[]);
    }

    /// What interfaces and unions have in common. `kind` says in the documentation which of them it is.
    fn write_abstract_type(
        &mut self,
        type_definition: &ExtendedType,
        kind: &str,
        members: &[&Name],
        accessors: &[Accessor],
    ) {
        let api = self.api;
        let name = self.names[type_definition.name()].clone();
        emit!(self, "\n{api}::graphql_abstract! {{");
        self.write_docs(
            "    ",
            type_definition.description().map(|it| &**it),
            &format!("The {kind} `{}` of the schema.", type_definition.name()),
        );
        let members: Vec<_> = members.iter().map(|member| self.names[*member].as_str()).collect();
        let members = members.join(", ");
        emit!(self, "    pub enum {name} = \"{}\" {{ {members} }}\n}}", type_definition.name());
        if is_node(type_definition) {
            self.write_impl("reflect::NodeOutput", &name, "");
        }
        if !accessors.is_empty() {
            self.write_output_getters(&name, "self.base()", accessors);
        }
        self.write_field_module(&name, accessors, true);
    }

    /// An object type: the struct, its builder, the field markers, and what its resolvers need.
    fn write_object(&mut self, type_definition: &ExtendedType, object: &Node<ObjectType>) {
        let fields: Vec<_> = object.fields.values().filter(|field| is_usable(field, &self.foreign)).collect();
        let accessors = self.output_accessors(type_definition, fields.iter().map(|field| &****field));

        let api = self.api;
        let name = self.names[&object.name].clone();
        let builder = self.reserved_names.reserve(format!("{name}Builder"));
        emit!(self, "\n{api}::graphql_object! {{");
        self.write_docs("    ", object.description.as_deref(), &format!("The type `{}` of the schema.", object.name));
        emit!(self, "    pub struct {name} = \"{}\", {builder};\n}}", object.name);
        self.write_output_getters(&name, "self.0", &accessors);
        self.write_builder_setters(&builder, &accessors);
        if is_node(type_definition) {
            self.write_node_traits(object, &name);
        }
        self.write_root_traits(object, &name);
        self.write_own_type(object, &name);
        if is_edge(object) {
            self.write_edge_trait(&name, accessor_of(&accessors, "node"));
        }
        if is_connection(object) {
            self.write_connection_traits(&name, &builder, accessor_of(&accessors, "edges"));
        }
        let (module, markers) = self.write_field_module(&name, &accessors, true);
        let path = path_from_query_root(self.schema, object);
        for (field, marker) in fields.into_iter().zip(markers) {
            let marker = format!("{module}::{marker}");
            let arguments_type = self.write_arguments(object, field);
            if let Some(path) = &path {
                self.write_root_object_trait(path, field, &marker, &arguments_type);
            }
            if !is_foreign(field, &self.foreign) {
                let body = format!("    type Arguments = {arguments_type};");
                self.write_impl("access_check::OwnField", &marker, &body);
            }
            if let Some(resolver) = ResolverConfig::of(&field.directives) {
                self.write_resolver_traits(object, &marker, &arguments_type, resolver);
            }
        }
    }

    /// The traits of a type that implements `Node`, and of its resolver if it has one.
    fn write_node_traits(&mut self, object: &ObjectType, name: &str) {
        self.write_impl("reflect::NodeOutput", name, "");
        self.write_impl("reflect::NodeObject", name, "");
        let Some(resolver) = ResolverConfig::of(&object.directives.0) else { return };
        let body = format!("    const IS_SELECTIVE: bool = {};", resolver.is_selective);
        self.write_impl("resolver::ResolverNode", name, &body);
        let kind = if resolver.is_batching { "BatchedNode" } else { "UnbatchedNode" };
        self.write_impl(&format!("resolver::{kind}"), name, "");
        if resolver.is_selective {
            self.write_impl("resolver::SelectiveNode", name, "");
        }
    }

    /// The trait of the query type or of the mutation type. All other types get none.
    fn write_root_traits(&mut self, object: &ObjectType, name: &str) {
        if is_root(&self.schema.schema_definition.query, object) {
            self.write_impl("reflect::Query", name, "");
        }
        if is_root(&self.schema.schema_definition.mutation, object) {
            self.write_impl("reflect::Mutation", name, "");
        }
    }

    /// The trait of a type that this module can have access checks for. The objects of the other types without it are never
    /// checked: the root types, and those that group mutations.
    fn write_own_type(&mut self, object: &Node<ObjectType>, name: &str) {
        let is_query = is_root(&self.schema.schema_definition.query, object);
        let is_subscription = is_root(&self.schema.schema_definition.subscription, object);
        let is_mutation = self.mutation_types.contains(&object.name);
        if !is_foreign(object, &self.foreign) && !is_query && !is_subscription && !is_mutation {
            self.write_impl("access_check::OwnType", name, "");
        }
    }

    /// The trait of a type with `@edge`, which names the type of its field `node`.
    fn write_edge_trait(&mut self, name: &str, node: &Accessor) {
        let node = self.non_null_text(node.field_type, &node.base, Place::TopLevel);
        self.write_impl("reflect::Edge", name, &format!("    type Node = {node};"));
    }

    /// The traits of a type with `@connection` and of its builder, which name the type of the edges.
    fn write_connection_traits(&mut self, name: &str, builder: &str, edges: &Accessor) {
        let api = self.api;
        let edge = self.base_text(&edges.base, Place::TopLevel);
        self.write_impl("reflect::Connection", name, &format!("    type Edge = {edge};"));
        let object_builder = format!("{api}::object_builder::ObjectBuilder<{name}>");
        let body = format!(
            "    type Connection = {name};\n    \
             fn object_builder(&mut self) -> &mut {object_builder} {{\n        \
             &mut self.0\n    }}"
        );
        self.write_impl("connection::ConnectionBuilder", builder, &body);
    }

    /// The trait of a field that gives one object and can be reached from the query type. `path` are the fields that lead
    /// from there to the type of the field.
    fn write_root_object_trait(&mut self, path: &[Name], field: &FieldDefinition, marker: &str, arguments_type: &str) {
        let is_object = self.schema.get_object(field.ty.inner_named_type()).is_some();
        if !is_object || field.ty.is_list() {
            return;
        }
        let path: Vec<_> = path.iter().chain([&field.name]).map(|name| format!("\"{name}\"")).collect();
        let path = path.join(", ");
        let body =
            format!("    type Arguments = {arguments_type};\n    const PATH: &'static [&'static str] = &[{path}];");
        self.write_impl("reflect::RootObjectField", marker, &body);
    }

    /// The traits of a field marker with `@resolver`, which decide the kind of resolver that fits it.
    fn write_resolver_traits(
        &mut self,
        object: &ObjectType,
        marker: &str,
        arguments_type: &str,
        resolver: ResolverConfig,
    ) {
        let query = &self.names[self.query];
        let is_selective = resolver.is_selective;
        let body = format!(
            "    type Query = {query};\n    type Arguments = {arguments_type};\n    \
             const IS_SELECTIVE: bool = {is_selective};"
        );
        self.write_impl("resolver::ResolverField", marker, &body);
        if is_root(&self.schema.schema_definition.subscription, object) {
            self.write_impl("resolver::SubscriptionField", marker, "");
            return;
        }
        let batching = if resolver.is_batching { "BatchedField" } else { "UnbatchedField" };
        self.write_impl(&format!("resolver::{batching}"), marker, "");
        let is_mutation = self.mutation_types.contains(&object.name);
        let parent = if is_mutation { "MutationField" } else { "HasObjectValue" };
        self.write_impl(&format!("resolver::{parent}"), marker, "");
        if is_selective {
            self.write_impl("resolver::SelectiveField", marker, "");
        }
    }

    /// A getter for each field of an input.
    fn write_input_getters(&mut self, name: &str, accessors: &[Accessor]) {
        let api = self.api;
        emit!(self, "impl {name} {{");
        for Accessor { name, description, function, field_type, base, .. } in accessors {
            self.write_docs("    ", *description, &format!("The value of `{name}`."));
            let rust_type = self.type_text(field_type, base, Place::TopLevel);
            emit!(self, "    pub fn {function}(&self) -> {api}::Result<{rust_type}> {{");
            emit!(self, "        self.0.read(\"{name}\")\n    }}");
        }
        emit!(self, "}}");
    }

    /// An input object type.
    fn write_input_object(&mut self, input: &InputObjectType) {
        let name = self.names[&input.name].clone();
        let accessors = self.input_accessors(ReservedNames::default(), input.fields.values().map(|field| &***field));
        self.write_input(&name, &input.name, input.description.as_deref(), &accessors, "");
    }

    /// The struct, builder, getters, setters and markers of an input type or of the arguments of a field.
    fn write_input(
        &mut self,
        name: &str,
        schema_name: &str,
        description: Option<&str>,
        accessors: &[Accessor],
        arguments_of: &str,
    ) {
        let api = self.api;
        let builder = self.reserved_names.reserve(format!("{name}Builder"));
        emit!(self, "\n{api}::graphql_input! {{");
        self.write_docs("    ", description, &format!("The input type `{}` of the schema.", schema_name));
        emit!(self, "    pub struct {name} = \"{schema_name}\", {builder}{arguments_of};\n}}");
        self.write_input_getters(name, accessors);
        self.write_builder_setters(&builder, accessors);
        self.write_field_module(name, accessors, false);
    }

    /// The arguments of a field, with the names and types of their getters.
    fn argument_accessors<'f>(&self, field: &'f FieldDefinition) -> Vec<Accessor<'f>> {
        let mut reserved_names = ReservedNames::default();
        if self.has_page_arguments(field) {
            // Rust would call the getter in place of the function, and `validate()` would check nothing.
            for function in PAGE_FUNCTIONS {
                reserved_names.reserve(function.into());
            }
        }
        self.input_accessors(reserved_names, field.arguments.iter().map(|argument: &Node<_>| &**argument))
    }

    /// Whether the field gives a connection and has arguments that choose a page of it.
    fn has_page_arguments(&self, field: &FieldDefinition) -> bool {
        let result = self.schema.get_object(field.ty.inner_named_type());
        result.is_some_and(|result| is_connection(result))
            && field.arguments.iter().any(|argument| PAGE_ARGUMENTS.contains(&argument.name.as_str()))
    }

    /// Writes the type for the arguments of a field, and gives its name. A field without arguments needs no type of its
    /// own.
    fn write_arguments(&mut self, object: &ObjectType, field: &FieldDefinition) -> String {
        if field.arguments.is_empty() {
            return format!("{}::input::NoArguments", self.api);
        }
        let accessors = self.argument_accessors(field);
        let name = self.argument_struct_names[&(object.name.clone(), field.name.clone())].clone();
        let schema_name = format!("{}_{}_Arguments", object.name, capitalized(&field.name));
        let description = format!("The arguments of `{}.{}`.", object.name, field.name);
        let arguments_of = format!(", arguments of \"{}\", \"{}\"", object.name, field.name);
        self.write_input(&name, &schema_name, Some(&description), &accessors, &arguments_of);
        if self.has_page_arguments(field) {
            self.write_page_arguments(&name, &accessors);
        }
        name
    }

    /// The function `paging` of arguments that choose a page. It gives them in the variant of `Paging` that fits: pages
    /// from the start of the list, from its end, or both.
    fn write_page_arguments(&mut self, name: &str, accessors: &[Accessor]) {
        let api = self.api;
        let (none, ok) = (standard_path("None"), standard_path("Ok"));
        let find = |argument: &str| accessors.iter().find(|accessor| accessor.name == argument);
        let is_forward = find("first").is_some() || find("after").is_some();
        let is_backward = find("last").is_some() || find("before").is_some();
        let (variant, arguments): (&str, &[&str]) = match (is_forward, is_backward) {
            (true, true) => ("Multidirectional", &["first", "after", "last", "before"]),
            (true, false) => ("Forward", &["first", "after"]),
            _ => ("Backward", &["last", "before"]),
        };

        let mut body = format!("    fn paging(&self) -> {api}::Result<{api}::input::Paging> {{\n");
        body += &format!("        {ok}({api}::input::Paging::{variant} {{\n");
        for argument in arguments {
            let value = match find(argument) {
                Some(accessor) => format!("self.{}()?", accessor.function),
                None => none.to_owned(),
            };
            body += &format!("            {argument}: {value},\n");
        }
        body += "        })\n    }";
        self.write_impl("input::ConnectionArguments", name, &body);
    }
}

/// Reserves a name for the struct with the arguments of each field that has some, such as `QueryFilmArguments`. The key is
/// the type and the field.
///
/// Two can want the same name. The map has the order of the alphabet, because who gets it must not depend on the order in
/// the schema.
fn reserve_argument_struct_names(
    schema: &GraphQLSchema,
    names: &HashMap<Name, String>,
    foreign: &HashSet<FileId>,
    reserved_names: &mut ReservedNames,
) -> BTreeMap<(Name, Name), String> {
    let mut struct_names = BTreeMap::new();
    for object in schema.types.values().filter_map(ExtendedType::as_object) {
        let Some(name) = names.get(&object.name) else { continue };
        let fields: Vec<_> = object.fields.values().filter(|field| is_usable(field, foreign)).collect();
        let markers = ReservedNames::default().reserve_all(fields.iter().map(|field| field.name.as_str()), pascal_case);
        for (field, marker) in fields.into_iter().zip(markers) {
            if !field.arguments.is_empty() {
                struct_names.insert((object.name.clone(), field.name.clone()), format!("{name}{marker}Arguments"));
            }
        }
    }
    for name in struct_names.values_mut() {
        *name = reserved_names.reserve(std::mem::take(name));
    }
    struct_names
}

/// Reserves a name for the Rust module with the field markers of each type and of each struct for arguments. The key is
/// the Rust name of the type or the struct. Enums have no fields, so they need none.
///
/// Two can want the same module. The types go by the alphabet, because who gets it must not depend on the order in the
/// schema.
fn reserve_field_module_names(
    types: &[&ExtendedType],
    names: &HashMap<Name, String>,
    argument_struct_names: &BTreeMap<(Name, Name), String>,
    reserved_names: &mut ReservedNames,
) -> HashMap<String, String> {
    let mut with_fields = vec![];
    for type_definition in types {
        if !type_definition.is_enum() {
            with_fields.push(&names[type_definition.name()]);
        }
    }
    with_fields.sort();
    with_fields.extend(argument_struct_names.values());

    let mut module_names = HashMap::new();
    for name in with_fields {
        module_names.insert(name.clone(), reserved_names.reserve(snake_case(name)));
    }
    module_names
}

/// Whether this module can use the field: it is not backing data of another module. `foreign` are the files of those.
fn is_usable(field: &Node<FieldDefinition>, foreign: &HashSet<FileId>) -> bool {
    field.ty.inner_named_type() != "BackingData" || !is_foreign(field, foreign)
}

/// Whether the type or the field is in one of the `foreign` files.
fn is_foreign<T>(definition: &Node<T>, foreign: &HashSet<FileId>) -> bool {
    definition.location().is_some_and(|location| foreign.contains(&location.file_id()))
}

/// The path of a name in the standard library, such as `::std::vec::Vec` for `Vec`.
fn standard_path(name: &str) -> &'static str {
    let (_, path) = STANDARD_NAMES.iter().find(|(short, _)| *short == name).expect("a known standard name");
    path
}

/// Whether this is the root type that the schema names, such as its query type.
fn is_root(root: &Option<ComponentName>, object: &ObjectType) -> bool {
    root.as_ref().is_some_and(|root| root.name == object.name)
}

/// The field `name`, which the rules for schemas require of this type, such as `edges` of a type with `@connection`.
fn accessor_of<'a>(accessors: &'a [Accessor<'a>], name: &str) -> &'a Accessor<'a> {
    accessors.iter().find(|accessor| accessor.name == name).expect("the rules for schemas require the field")
}

/// The lines of a description in the way that Rust and `rustdoc` need them.
fn documentation_lines(description: &str) -> Vec<String> {
    // Rust allows neither of them in a comment: a `\r` alone, and characters that change the direction of text.
    let description = description.replace("\r\n", "\n").replace('\r', "\n").replace(is_direction, "");
    let mut lines = vec![];
    // What the block of code that a line is in started with.
    let mut fence: Option<&str> = None;
    for line in description.lines() {
        // `rustdoc` takes indented lines and code without a language for Rust, and warns that it is not valid.
        let line = line.trim();
        let (marks, language) = code_fence(line).unwrap_or_default();
        let starts_block = fence.is_none() && !marks.is_empty();
        let ends_block = fence.is_some_and(|open| marks.starts_with(open)) && language.is_empty();
        if starts_block {
            fence = Some(marks);
        }
        if ends_block {
            fence = None;
        }
        if starts_block && language.is_empty() {
            lines.push(format!("{line}text"));
        } else {
            lines.push(line.to_owned());
        }
    }
    lines
}

/// The marks that a block of code starts or ends with, and what follows them. The block can be in a quote or a list.
fn code_fence(line: &str) -> Option<(&str, &str)> {
    let line = line.trim_start_matches(['>', '-', '*', '+', ' ']);
    let mark = line.chars().next().filter(|c| matches!(c, '`' | '~'))?;
    let (marks, language) = line.split_at(line.len() - line.trim_start_matches(mark).len());
    // Marks of the same kind behind them make it code within a line.
    (marks.len() >= 3 && !language.contains('`')).then_some((marks, language.trim()))
}

/// Whether the character changes the direction in which the text around it is shown.
fn is_direction(c: char) -> bool {
    matches!(c, '\u{202A}'..='\u{202E}' | '\u{2066}'..='\u{2069}')
}

/// As upstream names the arguments of fields.
fn capitalized(name: &str) -> String {
    let (first, rest) = name.split_at(1);
    first.to_uppercase() + rest
}
