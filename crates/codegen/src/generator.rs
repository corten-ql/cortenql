use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use apollo_compiler::ast::{FieldDefinition, InputValueDefinition, Type};
use apollo_compiler::schema::{EnumType, ExtendedType, InputObjectType, ObjectType};
use apollo_compiler::{Name, Node};
use viaduct_errors::throwable::Throwable;
use viaduct_graphql::graph_ql_schema::GraphQLSchema;

use crate::names::{enum_value_name, pascal_case, snake_case, Scope};
use crate::schema_rules::{
    global_id_target, global_id_target_of_input, implements, invalid, is_connection, is_edge, is_node, mutation_types,
    path_from_query_root, ResolverConfig,
};

/// Types of the standard library that the code uses. A type of the schema can have the same name.
const STANDARD_TYPES: [(&str, &str); 3] =
    [("Option", "::std::option::Option"), ("Vec", "::std::vec::Vec"), ("String", "::std::string::String")];

/// Generates the code for all types of a schema.
pub fn generate(schema: &GraphQLSchema) -> Result<String, Throwable> {
    let mut generator = Generator::new(schema);
    for ty in generator.types.clone() {
        match ty {
            ExtendedType::Object(object) => generator.object(ty, object)?,
            ExtendedType::Interface(interface) => {
                let objects = schema.types.values().filter_map(ExtendedType::as_object);
                let members = objects.filter(|object| implements(&object.implements_interfaces, &interface.name));
                let members = members.map(|object| object.name.clone()).collect();
                let fields = interface.fields.values().map(|field| &***field).collect();
                generator.abstract_type(ty, members, fields)?;
            }
            ExtendedType::Union(union) => {
                let members = union.members.iter().map(|member| member.name.clone()).collect();
                generator.abstract_type(ty, members, vec![])?;
            }
            ExtendedType::Enum(definition) => generator.enum_type(definition),
            ExtendedType::InputObject(input) => generator.input_object(input)?,
            ExtendedType::Scalar(_) => {}
        }
    }
    Ok(generator.code)
}

struct Generator<'a> {
    schema: &'a GraphQLSchema,
    /// The types to generate code for.
    types: Vec<&'a ExtendedType>,
    /// The Rust name of each of these types.
    names: HashMap<Name, String>,
    /// All names at the top level of the code.
    scope: Scope,
    /// The standard types that need their full path.
    shadowed: HashSet<&'static str>,
    mutation_types: HashSet<Name>,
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
    name: &'a Name,
    description: Option<&'a str>,
    function: String,
    /// Gives the failure of the field, if there was one.
    strict_function: String,
    ty: &'a Type,
    /// The type without lists and nulls.
    base: Base,
}

/// The base type of a field.
enum Base {
    /// Is not affected by the place.
    Fixed(String),
    Generated(String),
    /// With the type of the node.
    GlobalID(String),
}

macro_rules! emit {
    ($generator:expr, $($arg:tt)*) => {
        writeln!($generator.code, $($arg)*).expect("writing to a string does not fail")
    };
}

impl<'a> Generator<'a> {
    fn new(schema: &'a GraphQLSchema) -> Self {
        let is_generated =
            |ty: &&ExtendedType| !ty.name().starts_with("__") && !matches!(ty, ExtendedType::Scalar(_));
        let types: Vec<_> = schema.types.values().filter(is_generated).collect();
        let mut scope = Scope::default();
        let names: HashMap<_, _> =
            types.iter().map(|ty| (ty.name().clone(), scope.add(pascal_case(ty.name())))).collect();
        let field_names = types.iter().flat_map(|ty| field_names(ty)).map(|name| pascal_case(name));
        let taken: HashSet<_> = field_names.chain(names.values().cloned()).collect();
        let shadowed = STANDARD_TYPES.iter().map(|(name, _)| *name).filter(|name| taken.contains(*name)).collect();
        let code = "// Generated from the GraphQL schema. Do not edit.\n".to_owned();
        Self { schema, types, names, scope, shadowed, mutation_types: mutation_types(schema), code }
    }

    fn standard(&self, name: &'static str) -> &'static str {
        let (short, full) = STANDARD_TYPES.iter().find(|(short, _)| *short == name).expect("a known standard type");
        if self.shadowed.contains(short) {
            full
        } else {
            short
        }
    }

    fn base_text(&self, base: &Base, place: Place) -> String {
        let prefix = match place {
            Place::TopLevel => "",
            Place::FieldModule => "super::",
        };
        match base {
            Base::Fixed(text) => text.clone(),
            Base::Generated(name) => format!("{prefix}{name}"),
            Base::GlobalID(node) => format!("::viaduct_tenant_api::global_id::GlobalID<{prefix}{node}>"),
        }
    }
    /// The Rust type of a value.
    fn type_text(&self, ty: &Type, base: &Base, place: Place) -> String {
        let text = self.non_null_text(ty, base, place);
        if ty.is_non_null() {
            text
        } else {
            format!("{}<{text}>", self.standard("Option"))
        }
    }
    fn non_null_text(&self, ty: &Type, base: &Base, place: Place) -> String {
        if ty.is_list() {
            format!("{}<{}>", self.standard("Vec"), self.type_text(ty.item_type(), base, place))
        } else {
            self.base_text(base, place)
        }
    }

    fn scalar_or_generated(&self, ty: &Type) -> Base {
        let name = ty.inner_named_type();
        if let Some(name) = self.names.get(name) {
            return Base::Generated(name.clone());
        }
        let scalar = |name: &str| format!("::viaduct_tenant_api::scalars::{name}");
        Base::Fixed(match name.as_str() {
            "Int" => "i32".into(),
            "Short" => "i16".into(),
            "Byte" => "i8".into(),
            "Long" => "i64".into(),
            "Float" => "f64".into(),
            "Boolean" => "bool".into(),
            "String" | "ID" => self.standard("String").into(),
            "Date" => scalar("NaiveDate"),
            "DateTime" => scalar("UtcDateTime"),
            "Time" => scalar("OffsetTime"),
            "BigInteger" => scalar("BigInteger"),
            "BigDecimal" => scalar("BigDecimal"),
            _ => scalar("JsonValue"),
        })
    }
    fn output_base(&self, parent: &ExtendedType, field: &FieldDefinition) -> Result<Base, Throwable> {
        match field.ty.inner_named_type().as_str() {
            "ID" => {
                if let Some(target) = global_id_target(self.schema, parent, field)? {
                    return Ok(Base::GlobalID(self.names[&target].clone()));
                }
            }
            "BackingData" => {
                let directive = field.directives.get("backingData");
                let class = directive.and_then(|it| it.specified_argument_by_name("class")?.as_str());
                let class = class.ok_or_else(|| {
                    let name = &field.name;
                    invalid(format!("Backing data field {name} must have @backingData directive defined in schema."))
                })?;
                return Ok(Base::Fixed(format!("::viaduct_tenant_api::scalars::BackingData<{class}>")));
            }
            _ => {}
        }
        Ok(self.scalar_or_generated(&field.ty))
    }
    fn input_base(&self, field: &InputValueDefinition) -> Result<Base, Throwable> {
        if *field.ty.inner_named_type() == "ID" {
            if let Some(target) = global_id_target_of_input(self.schema, field)? {
                return Ok(Base::GlobalID(self.names[&target].clone()));
            }
        }
        Ok(self.scalar_or_generated(&field.ty))
    }

    fn output_accessors<'f>(
        &self,
        parent: &ExtendedType,
        fields: impl IntoIterator<Item = &'f FieldDefinition>,
    ) -> Result<Vec<Accessor<'f>>, Throwable> {
        let mut scope = Scope::default();
        let accessor = |field: &'f FieldDefinition| {
            Ok(Accessor {
                name: &field.name,
                description: field.description.as_deref(),
                function: scope.add(snake_case(&field.name)),
                strict_function: scope.add(snake_case(&field.name) + "_or_throw"),
                ty: &field.ty,
                base: self.output_base(parent, field)?,
            })
        };
        fields.into_iter().map(accessor).collect()
    }
    fn input_accessors<'f>(
        &self,
        fields: impl IntoIterator<Item = &'f InputValueDefinition>,
    ) -> Result<Vec<Accessor<'f>>, Throwable> {
        let mut scope = Scope::default();
        let accessor = |field: &'f InputValueDefinition| {
            Ok(Accessor {
                name: &field.name,
                description: field.description.as_deref(),
                function: scope.add(snake_case(&field.name)),
                strict_function: scope.add(snake_case(&field.name) + "_or_throw"),
                ty: &field.ty,
                base: self.input_base(field)?,
            })
        };
        fields.into_iter().map(accessor).collect()
    }

    fn docs(&mut self, indent: &str, description: Option<&str>) {
        let mut is_code = false;
        for line in description.into_iter().flat_map(str::lines) {
            // Without this, indented lines and code would be run as tests of the documentation.
            let line = line.trim();
            let language = if line == "```" && !is_code { "text" } else { "" };
            is_code ^= line.starts_with("```");
            let text = format!("{indent}/// {line}{language}");
            emit!(self, "{}", text.trim_end());
        }
    }

    fn enum_type(&mut self, definition: &EnumType) {
        emit!(self, "\n::viaduct_tenant_api::graphql_enum! {{");
        self.docs("    ", definition.description.as_deref());
        emit!(self, "    pub enum {} = \"{}\" {{", self.names[&definition.name], definition.name);
        let mut scope = Scope::default();
        for value in definition.values.values() {
            self.docs("        ", value.description.as_deref());
            emit!(self, "        {} = \"{}\",", scope.add(enum_value_name(&value.value)), value.value);
        }
        emit!(self, "    }}\n}}");
    }

    fn builder_setters(&mut self, builder: &str, accessors: &[Accessor]) {
        emit!(self, "impl {builder} {{");
        for Accessor { name, function, ty, base, .. } in accessors {
            let ty = self.type_text(ty, base, Place::TopLevel);
            let value = format!("impl ::viaduct_tenant_api::output_value::IntoField<{ty}>");
            emit!(self, "    pub fn {function}(mut self, value: {value}) -> Self {{");
            emit!(self, "        self.0.put(\"{name}\", value.into_field());\n        self\n    }}");
        }
        emit!(self, "}}");
    }

    fn output_getters(&mut self, name: &str, base: &str, accessors: &[Accessor]) {
        emit!(self, "impl {name} {{");
        for Accessor { name, description, function, strict_function, ty, base: base_type } in accessors {
            self.docs("    ", *description);
            let soft = format!("{}<{}>", self.standard("Option"), self.non_null_text(ty, base_type, Place::TopLevel));
            let strict = self.type_text(ty, base_type, Place::TopLevel);
            emit!(self, "    pub fn {function}(&self) -> ::viaduct_tenant_api::Result<{soft}> {{");
            emit!(self, "        {base}.read(\"{name}\", None)\n    }}");
            emit!(self, "    /// Like [`{function}`](Self::{function}), but gives the failure if there was one.");
            emit!(self, "    pub fn {strict_function}(&self) -> ::viaduct_tenant_api::Result<{strict}> {{");
            emit!(self, "        {base}.read_or_throw(\"{name}\", None)\n    }}");
        }
        emit!(self, "}}");
    }

    /// Opens the module with the markers for the fields of a type. Gives its name, and the names of
    /// the markers.
    fn field_module(&mut self, parent: &str, accessors: &[Accessor], is_output: bool) -> (String, Vec<String>) {
        let module = self.scope.add(snake_case(parent));
        emit!(
            self,
            "/// The fields of [`{parent}`].\npub mod {module} {{\n    ::viaduct_tenant_api::graphql_fields! {{"
        );
        let mut scope = Scope::default();
        let mut markers = vec![];
        for Accessor { name, ty, base, .. } in accessors {
            let marker = scope.add(pascal_case(name));
            let value = if is_output {
                let value = self.type_text(ty, base, Place::FieldModule);
                let composite = match self.schema.types.get(ty.inner_named_type()) {
                    Some(ExtendedType::Object(_) | ExtendedType::Interface(_) | ExtendedType::Union(_)) => {
                        format!(", composite {}", self.base_text(base, Place::FieldModule))
                    }
                    _ => String::new(),
                };
                format!(" => {value}{composite}")
            } else {
                String::new()
            };
            emit!(self, "        pub {marker}: super::{parent}, \"{name}\"{value};");
            markers.push(marker);
        }
        if is_output {
            emit!(self, "        pub {}: super::{parent}, \"__typename\";", scope.add("Typename".into()));
        }
        emit!(self, "    }}\n}}");
        (module, markers)
    }

    fn implement(&mut self, trait_name: &str, name: &str, body: &str) {
        let body = if body.is_empty() { "{}".to_owned() } else { format!("{{\n{body}\n}}") };
        emit!(self, "impl ::viaduct_tenant_api::{trait_name} for {name} {body}");
    }

    fn abstract_type(
        &mut self,
        ty: &ExtendedType,
        members: Vec<Name>,
        fields: Vec<&FieldDefinition>,
    ) -> Result<(), Throwable> {
        let name = self.names[ty.name()].clone();
        let accessors = self.output_accessors(ty, fields)?;
        emit!(self, "\n::viaduct_tenant_api::graphql_abstract! {{");
        self.docs("    ", ty.description().map(|it| &**it));
        let members: Vec<_> = members.iter().map(|member| &*self.names[member]).collect();
        let members = members.join(", ");
        emit!(self, "    pub enum {name} = \"{}\" {{ {members} }}\n}}", ty.name());
        if is_node(ty) {
            self.implement("reflect::NodeOutput", &name, "");
        }
        if !accessors.is_empty() {
            self.output_getters(&name, "self.base()", &accessors);
        }
        self.field_module(&name, &accessors, true);
        Ok(())
    }

    fn object(&mut self, ty: &ExtendedType, object: &ObjectType) -> Result<(), Throwable> {
        let name = self.names[&object.name].clone();
        let builder = self.scope.add(format!("{name}Builder"));
        let accessors = self.output_accessors(ty, object.fields.values().map(|field| &***field))?;
        emit!(self, "\n::viaduct_tenant_api::graphql_object! {{");
        self.docs("    ", object.description.as_deref());
        emit!(self, "    pub struct {name} = \"{}\", {builder};\n}}", object.name);
        self.output_getters(&name, "self.0", &accessors);
        self.builder_setters(&builder, &accessors);
        self.object_traits(ty, object, &name, &builder, &accessors)?;
        let (module, markers) = self.field_module(&name, &accessors, true);
        let path = path_from_query_root(self.schema, object)?;
        for (field, marker) in object.fields.values().zip(markers) {
            let marker = format!("{module}::{marker}");
            let is_object = self.schema.get_object(field.ty.inner_named_type()).is_some();
            let root_path = path.as_ref().filter(|_| is_object && !field.ty.is_list());
            let resolver = ResolverConfig::of(&field.directives);
            let arguments = if field.arguments.is_empty() {
                "::viaduct_tenant_api::input::NoArguments".to_owned()
            } else {
                self.arguments(object, &name, field)?
            };
            if let Some(path) = root_path {
                let path: Vec<_> = path.iter().chain([&field.name]).map(|name| format!("\"{name}\"")).collect();
                let body = format!(
                    "    type Arguments = {arguments};\n    const PATH: &'static [&'static str] = &[{}];",
                    path.join(", ")
                );
                self.implement("reflect::RootObjectField", &marker, &body);
            }
            if let Some(resolver) = resolver {
                self.resolver_field(object, field, &marker, &arguments, resolver)?;
            }
        }
        Ok(())
    }

    fn object_traits(
        &mut self,
        ty: &ExtendedType,
        object: &ObjectType,
        name: &str,
        builder: &str,
        accessors: &[Accessor],
    ) -> Result<(), Throwable> {
        if is_node(ty) {
            self.implement("reflect::NodeOutput", name, "");
            self.implement("reflect::NodeObject", name, "");
            if let Some(resolver) = ResolverConfig::of(&object.directives.0) {
                let body = format!("    const IS_SELECTIVE: bool = {};", resolver.is_selective);
                self.implement("resolver::ResolverNode", name, &body);
                let kind = if resolver.is_batching { "BatchedNode" } else { "UnbatchedNode" };
                self.implement(&format!("resolver::{kind}"), name, "");
                if resolver.is_selective {
                    self.implement("resolver::SelectiveNode", name, "");
                }
            }
        }
        let is_root = |root: &Option<apollo_compiler::schema::ComponentName>| {
            root.as_ref().is_some_and(|root| root.name == object.name)
        };
        let (is_query, is_mutation) =
            (is_root(&self.schema.schema_definition.query), is_root(&self.schema.schema_definition.mutation));
        if is_query {
            self.implement("reflect::Query", name, "");
        }
        if is_mutation {
            self.implement("reflect::Mutation", name, "");
        }
        let find = |field: &str| accessors.iter().find(|accessor| accessor.name == field);
        if is_edge(object) {
            let node = find("node").ok_or_else(|| invalid(format!("@edge type {} has no `node` field.", object.name)))?;
            let node = self.non_null_text(node.ty, &node.base, Place::TopLevel);
            self.implement("reflect::Edge", name, &format!("    type Node = {node};"));
        }
        if is_connection(object) {
            let edges = find("edges").ok_or_else(|| {
                invalid(format!("Connection type '{}' has @connection directive but no edge type", object.name))
            })?;
            let edge = self.base_text(&edges.base, Place::TopLevel);
            self.implement("reflect::Connection", name, &format!("    type Edge = {edge};"));
            let object_builder = format!("::viaduct_tenant_api::object_builder::ObjectBuilder<{name}>");
            let body = format!(
                "    type Connection = {name};\n    \
                 fn object_builder(&mut self) -> &mut {object_builder} {{\n        \
                 &mut self.0\n    }}"
            );
            self.implement("connection::ConnectionBuilder", builder, &body);
        }
        Ok(())
    }

    fn resolver_field(
        &mut self,
        object: &ObjectType,
        field: &FieldDefinition,
        marker: &str,
        arguments: &str,
        resolver: ResolverConfig,
    ) -> Result<(), Throwable> {
        let coordinate = format!("{}.{}", object.name, field.name);
        if self.mutation_types.contains(&object.name) {
            // Running such a resolver again would repeat its side effects.
            for (name, is_set) in [("isSelective", resolver.is_selective), ("isBatching", resolver.is_batching)] {
                if is_set {
                    let message = format!("@resolver({name}: true) is not supported on mutation field {coordinate}");
                    return Err(invalid(message));
                }
            }
        }
        let query = self.schema.schema_definition.query.as_ref();
        let query = query.ok_or_else(|| invalid("The schema has no query type".into()))?;
        let body = format!(
            "    type Query = {};\n    type Arguments = {arguments};\n    const IS_SELECTIVE: bool = {};",
            self.names[&query.name], resolver.is_selective
        );
        self.implement("resolver::ResolverField", marker, &body);
        let is_mutation =
            self.schema.schema_definition.mutation.as_ref().is_some_and(|root| root.name == object.name);
        let mut traits = vec![
            if resolver.is_batching { "BatchedField" } else { "UnbatchedField" },
            if is_mutation { "MutationField" } else { "HasObjectValue" },
        ];
        if resolver.is_selective {
            traits.push("SelectiveField");
        }
        for name in traits {
            self.implement(&format!("resolver::{name}"), marker, "");
        }
        Ok(())
    }

    fn input_getters(&mut self, name: &str, accessors: &[Accessor]) {
        emit!(self, "impl {name} {{");
        for Accessor { name, description, function, ty, base, .. } in accessors {
            self.docs("    ", *description);
            let ty = self.type_text(ty, base, Place::TopLevel);
            emit!(self, "    pub fn {function}(&self) -> ::viaduct_tenant_api::Result<{ty}> {{");
            emit!(self, "        self.0.read(\"{name}\")\n    }}");
        }
        emit!(self, "}}");
    }

    fn input_object(&mut self, input: &InputObjectType) -> Result<(), Throwable> {
        let name = self.names[&input.name].clone();
        let accessors = self.input_accessors(input.fields.values().map(|field| &***field))?;
        self.input(&name, &format!("\"{}\"", input.name), input.description.as_deref(), &accessors, "");
        Ok(())
    }

    fn input(
        &mut self,
        name: &str,
        schema_name: &str,
        description: Option<&str>,
        accessors: &[Accessor],
        arguments_of: &str,
    ) {
        let builder = self.scope.add(format!("{name}Builder"));
        emit!(self, "\n::viaduct_tenant_api::graphql_input! {{");
        self.docs("    ", description);
        emit!(self, "    pub struct {name} = {schema_name}, {builder}{arguments_of};\n}}");
        self.input_getters(name, accessors);
        self.builder_setters(&builder, accessors);
        self.field_module(name, accessors, false);
    }

    /// Generates the type for the arguments of a field, and gives its name.
    fn arguments(
        &mut self,
        object: &ObjectType,
        object_name: &str,
        field: &FieldDefinition,
    ) -> Result<String, Throwable> {
        let field_name = pascal_case(&field.name);
        let name = self.scope.add(format!("{object_name}{field_name}Arguments"));
        let accessors = self.input_accessors(field.arguments.iter().map(|argument: &Node<_>| &**argument))?;
        let description = format!("The arguments of `{}.{}`.", object.name, field.name);
        let schema_name = format!("\"{}_{}_Arguments\"", object.name, capitalized(&field.name));
        let arguments_of = format!(", arguments of \"{}\", \"{}\"", object.name, field.name);
        self.input(&name, &schema_name, Some(&description), &accessors, &arguments_of);
        let result = self.schema.get_object(field.ty.inner_named_type());
        if result.is_some_and(|result| is_connection(result)) {
            self.connection_arguments(&name, &accessors);
        }
        Ok(name)
    }

    /// Only if the field has arguments for pages.
    fn connection_arguments(&mut self, name: &str, accessors: &[Accessor]) {
        let find = |argument: &str| accessors.iter().find(|accessor| accessor.name == argument);
        let is_forward = find("first").or(find("after")).is_some();
        let is_backward = find("last").or(find("before")).is_some();
        let (kind, arguments): (_, &[&str]) = match (is_forward, is_backward) {
            (true, true) => ("Multidirectional", &["first", "after", "last", "before"]),
            (true, false) => ("Forward", &["first", "after"]),
            (false, true) => ("Backward", &["last", "before"]),
            (false, false) => return,
        };
        let arguments = arguments.iter().map(|argument| match find(argument) {
            Some(it) if it.ty.is_non_null() => format!("            {argument}: Some(self.{}()?),\n", it.function),
            Some(it) => format!("            {argument}: self.{}()?,\n", it.function),
            None => format!("            {argument}: None,\n"),
        });
        let body = format!(
            "    fn paging(&self) -> ::viaduct_tenant_api::Result<::viaduct_tenant_api::input::Paging> {{\n        \
             Ok(::viaduct_tenant_api::input::Paging::{kind} {{\n{}        }})\n    }}",
            arguments.collect::<String>()
        );
        self.implement("input::ConnectionArguments", name, &body);
    }
}

/// As upstream names the arguments of fields.
fn capitalized(name: &str) -> String {
    let (first, rest) = name.split_at(1);
    first.to_uppercase() + rest
}

fn field_names(ty: &ExtendedType) -> Vec<&Name> {
    match ty {
        ExtendedType::Object(object) => {
            let arguments = object.fields.values().flat_map(|field| &field.arguments);
            object.fields.keys().chain(arguments.map(|argument| &argument.name)).collect()
        }
        ExtendedType::Interface(interface) => interface.fields.keys().collect(),
        ExtendedType::InputObject(input) => input.fields.keys().collect(),
        _ => vec![],
    }
}
