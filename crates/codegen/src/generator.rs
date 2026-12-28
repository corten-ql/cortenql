//! Writes the Rust code for a schema.
//!
//! For each type the code is a call of a macro of `cortenql_module` (`graphql_object!`, `graphql_input!`,
//! `graphql_enum!`, `graphql_abstract!`), which has what all types of that kind share, followed by what depends
//! on the fields: getters, setters of the builder, a module of field markers (`graphql_fields!`), and the trait
//! implementations that say which fields and nodes have resolvers and of which kind.
use std::collections::{HashMap, HashSet};
use std::fmt::Write;

use apollo_compiler::ast::{FieldDefinition, InputValueDefinition, Type};
use apollo_compiler::parser::FileId;
use apollo_compiler::schema::{
    ComponentName, EnumType, ExtendedType, InputObjectType, InterfaceType, ObjectType, UnionType,
};
use apollo_compiler::{Name, Node};
use cortenql_errors::throwable::Throwable;
use cortenql_graphql::graphql_schema::GraphQLSchema;
use cortenql_graphql::source_location::at;

use crate::names::{enum_value_name, pascal_case, snake_case, Scope};
use crate::schema_rules::{
    global_id_target, global_id_target_of_input, implements, invalid, is_connection, is_edge, is_node, mutation_types,
    path_from_query_root, ResolverConfig,
};

/// What the code uses of the standard library. A type of the schema can have the same name.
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

/// Generates the code for all types of a schema, as one string that refers to `cortenql_module` directly.
///
/// The schema must already include CortenQL's defaults. For application code, use
/// [`generate_from_sources`](crate::generate_from_sources) or [`generate_from_files`](crate::generate_from_files).
pub fn generate(schema: &GraphQLSchema) -> Result<String, Throwable> {
    generate_with(schema, ApiPath::Internal, HashSet::new())
}

/// Generates the code for all types of a schema, as one string.
///
/// The schema must already have CortenQL's own definitions, as [`generate_from_sdl`](crate::generate_from_sdl) adds
/// them. Fails if a directive is used in a way that no code can be generated for, such as `@idOf` with a type
/// that is not a node.
///
/// `foreign` are the files of other modules. Their fields with backing data are left out, since only the module
/// that declares such a field has its Rust type.
pub(crate) fn generate_with(
    schema: &GraphQLSchema,
    api: ApiPath,
    foreign: HashSet<FileId>,
) -> Result<String, Throwable> {
    let mut generator = Generator::new(schema, api.text(), foreign);
    for ty in generator.types.clone() {
        match ty {
            ExtendedType::Object(object) => generator.write_object(ty, object)?,
            ExtendedType::Interface(interface) => generator.write_interface(ty, interface)?,
            ExtendedType::Union(union) => generator.write_union(ty, union),
            ExtendedType::Enum(definition) => generator.write_enum(definition),
            ExtendedType::InputObject(input) => generator.write_input_object(input)?,
            ExtendedType::Scalar(_) => {}
        }
    }
    Ok(generator.code)
}

/// The state while the code is written: the names that are taken, and the code so far.
///
/// Functions called `write_...` append to the code. All others only look something up.
struct Generator<'a> {
    schema: &'a GraphQLSchema,
    /// The types to generate code for.
    types: Vec<&'a ExtendedType>,
    /// The Rust name of each of these types.
    names: HashMap<Name, String>,
    /// The Rust names of the types for arguments, by the type and the field.
    arguments: HashMap<(Name, Name), String>,
    /// The Rust modules with the markers of all these types, by the Rust name of the type.
    modules: HashMap<String, String>,
    /// All names at the top level of the code.
    scope: Scope,
    /// The standard names that need their full path.
    shadowed: HashSet<&'static str>,
    /// The types whose fields run as mutations.
    mutation_types: HashSet<Name>,
    /// The files of other modules.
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
    ty: &'a Type,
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
    GlobalID(String),
}

/// Appends a line to the code of a generator.
macro_rules! emit {
    ($generator:expr, $($arg:tt)*) => {
        writeln!($generator.code, $($arg)*).expect("writing to a string does not fail")
    };
}

impl<'a> Generator<'a> {
    fn new(schema: &'a GraphQLSchema, api: &'static str, foreign: HashSet<FileId>) -> Self {
        let is_generated = |ty: &&ExtendedType| !ty.name().starts_with("__") && !matches!(ty, ExtendedType::Scalar(_));
        let types: Vec<_> = schema.types.values().filter(is_generated).collect();
        let mut scope = Scope::default();
        // The constant with the text of the schema, and the crates that code with `use schema::*` needs by name. The
        // module of a type called `Std` would hide `std`.
        for name in ["SDL", "cortenql", "std"] {
            scope.add(name.into());
        }
        let type_names = types.iter().map(|ty| ty.name());
        let rust_names = scope.add_all(type_names.clone().map(Name::as_str), pascal_case);
        let names: HashMap<_, _> = type_names.cloned().zip(rust_names).collect();
        let mut with_fields: Vec<_> = types.iter().filter(|ty| !ty.is_enum()).map(|ty| &names[ty.name()]).collect();
        with_fields.sort();
        let modules = with_fields.into_iter().map(|name| (name.clone(), scope.add(snake_case(name)))).collect();
        let field_names = types.iter().flat_map(|ty| field_names(ty)).map(|name| pascal_case(name));
        let taken: HashSet<_> = field_names.chain(names.values().cloned()).collect();
        let shadowed = STANDARD_NAMES.iter().map(|(name, _)| *name).filter(|name| taken.contains(*name)).collect();
        let code = "// Generated from the GraphQL schema. Do not edit.\n".to_owned();
        let mut generator = Self {
            schema,
            types,
            names,
            arguments: HashMap::new(),
            modules,
            scope,
            shadowed,
            mutation_types: mutation_types(schema),
            foreign,
            api,
            code,
        };
        generator.name_arguments();
        generator
    }

    /// Names the types for arguments and their modules, before any code is written. They go by the alphabet, since two
    /// can want the same name, and who gets it must not depend on the order in the schema.
    fn name_arguments(&mut self) {
        let schema = self.schema;
        let mut wanted = vec![];
        for object in schema.types.values().filter_map(ExtendedType::as_object) {
            let Some(name) = self.names.get(&object.name) else { continue };
            let fields: Vec<_> = object.fields.values().filter(|field| self.is_usable(field)).collect();
            let markers = Scope::default().add_all(fields.iter().map(|field| field.name.as_str()), pascal_case);
            for (field, marker) in fields.into_iter().zip(markers).filter(|(field, _)| !field.arguments.is_empty()) {
                wanted.push(((object.name.clone(), field.name.clone()), format!("{name}{marker}Arguments")));
            }
        }
        wanted.sort();
        for (field, name) in wanted {
            let name = self.scope.add(name);
            self.modules.insert(name.clone(), self.scope.add(snake_case(&name)));
            self.arguments.insert(field, name);
        }
    }

    /// Whether this module can use the field: it is not backing data of another module.
    fn is_usable(&self, field: &Node<FieldDefinition>) -> bool {
        let is_foreign = || field.location().is_some_and(|location| self.foreign.contains(&location.file_id()));
        field.ty.inner_named_type() != "BackingData" || !is_foreign()
    }

    /// A name of the standard library, with its path if a type of the schema hides it.
    fn standard(&self, name: &'static str) -> &'static str {
        let (short, full) = STANDARD_NAMES.iter().find(|(short, _)| *short == name).expect("a known standard name");
        if self.shadowed.contains(short) {
            full
        } else {
            short
        }
    }

    /// The Rust type that `@backingData` names. A name without a path, such as `Vec`, is the one of the standard
    /// library, also if a type of the schema has the same name.
    fn backing_class(&self, class: &str) -> String {
        let ends_name = |c: char| matches!(c, '<' | '>' | '(' | ')' | ',') || c.is_whitespace();
        let full = |name: &str| {
            let standard = STANDARD_NAMES.iter().find(|(short, _)| *short == name.trim_end_matches(ends_name));
            standard.map_or_else(|| name.to_owned(), |(short, _)| name.replacen(short, self.standard(short), 1))
        };
        class.split_inclusive(ends_name).map(full).collect()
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
            Base::GlobalID(node) => format!("{api}::global_id::GlobalID<{prefix}{node}>"),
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
    /// The Rust type of a value that is not null: without the outer `Option`.
    fn non_null_text(&self, ty: &Type, base: &Base, place: Place) -> String {
        if ty.is_list() {
            format!("{}<{}>", self.standard("Vec"), self.type_text(ty.item_type(), base, place))
        } else {
            self.base_text(base, place)
        }
    }

    /// The Rust type for a scalar, or the generated type with that name. Unknown scalars are JSON values.
    fn scalar_or_generated(&self, ty: &Type) -> Base {
        let api = self.api;
        let name = ty.inner_named_type();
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
            "String" | "ID" => self.standard("String").into(),
            "Date" => scalar("NaiveDate"),
            "DateTime" => scalar("UtcDateTime"),
            "Time" => scalar("OffsetTime"),
            "BigInteger" => scalar("BigInteger"),
            "BigDecimal" => scalar("BigDecimal"),
            _ => scalar("JsonValue"),
        })
    }
    /// The base type of an output field: global IDs and backing data have their own.
    fn output_base(&self, parent: &ExtendedType, field: &FieldDefinition) -> Result<Base, Throwable> {
        let api = self.api;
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
                return Ok(Base::Fixed(format!("{api}::scalars::BackingData<{}>", self.backing_class(class))));
            }
            _ => {}
        }
        Ok(self.scalar_or_generated(&field.ty))
    }
    /// The base type of an argument or of a field of an input type.
    fn input_base(&self, field: &InputValueDefinition) -> Result<Base, Throwable> {
        if *field.ty.inner_named_type() == "ID" {
            if let Some(target) = global_id_target_of_input(self.schema, field)? {
                return Ok(Base::GlobalID(self.names[&target].clone()));
            }
        }
        Ok(self.scalar_or_generated(&field.ty))
    }

    /// The fields of an output type with their Rust names, which are unique within the type.
    fn output_accessors<'f>(
        &self,
        parent: &ExtendedType,
        fields: impl IntoIterator<Item = &'f FieldDefinition>,
    ) -> Result<Vec<Accessor<'f>>, Throwable> {
        let fields: Vec<_> = fields.into_iter().collect();
        let mut scope = Scope::default();
        let functions = scope.add_all(fields.iter().map(|field| field.name.as_str()), snake_case);
        // After all fields, since one can be called `filmOrThrow`.
        let or_throw = |name: &str| snake_case(name) + "_or_throw";
        let strict_functions = scope.add_all(fields.iter().map(|field| field.name.as_str()), or_throw);
        let accessor = |((field, function), strict_function): ((&'f FieldDefinition, String), String)| {
            Ok(Accessor {
                name: &field.name,
                description: field.description.as_deref(),
                function,
                strict_function,
                ty: &field.ty,
                base: self.output_base(parent, field)?,
            })
        };
        fields.into_iter().zip(functions).zip(strict_functions).map(accessor).collect()
    }
    /// Like [`output_accessors`](Self::output_accessors), for arguments and the fields of input types. `scope` has the
    /// names that no getter can have.
    fn input_accessors<'f>(
        &self,
        mut scope: Scope,
        fields: impl IntoIterator<Item = &'f InputValueDefinition>,
    ) -> Result<Vec<Accessor<'f>>, Throwable> {
        let fields: Vec<_> = fields.into_iter().collect();
        let functions = scope.add_all(fields.iter().map(|field| field.name.as_str()), snake_case);
        let accessor = |(field, function): (&'f InputValueDefinition, String)| {
            Ok(Accessor {
                name: &field.name,
                description: field.description.as_deref(),
                function,
                // The values of an input cannot have failed.
                strict_function: String::new(),
                ty: &field.ty,
                base: self.input_base(field)?,
            })
        };
        fields.into_iter().zip(functions).map(accessor).collect()
    }

    /// Writes the description of the schema as documentation, or `fallback` if there is none.
    fn write_docs(&mut self, indent: &str, description: Option<&str>, fallback: &str) {
        let Some(description) = description.filter(|text| !text.trim().is_empty()) else {
            emit!(self, "{indent}/// {fallback}");
            return;
        };
        // Rust allows neither of them in a comment: a `\r` alone, and characters that change the direction of text.
        let description = description.replace("\r\n", "\n").replace('\r', "\n").replace(is_direction, "");
        // What the block of code that a line is in started with.
        let mut fence: Option<&str> = None;
        for line in description.lines() {
            // `rustdoc` takes indented lines and code without a language for Rust, and warns that it is not valid.
            let line = line.trim();
            let (marks, language) = code_fence(line).unwrap_or_default();
            let mut text = line.to_owned();
            match fence {
                Some(open) if marks.starts_with(open) && language.is_empty() => fence = None,
                None if !marks.is_empty() => {
                    fence = Some(marks);
                    if language.is_empty() {
                        text += "text";
                    }
                }
                _ => {}
            }
            // `cargo test` runs the code in documentation. Descriptions are not written for that, so it does not see them.
            emit!(self, "{indent}#[cfg_attr(not(doctest), doc = {text:?})]");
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
        let names = Scope::default().add_all(names, enum_value_name);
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
        for Accessor { name, function, ty, base, .. } in accessors {
            let ty = self.type_text(ty, base, Place::TopLevel);
            let value = format!("impl {api}::output_value::IntoField<{ty}>");
            emit!(self, "    /// Sets the field `{name}`.");
            emit!(self, "    pub fn {function}(mut self, value: {value}) -> Self {{");
            emit!(self, "        self.0.put(\"{name}\", value.into_field());\n        self\n    }}");
        }
        emit!(self, "}}");
    }

    /// Two getters for each field: one that gives `None` for a failed field, and one that gives the failure.
    fn write_output_getters(&mut self, name: &str, base: &str, accessors: &[Accessor]) {
        let (api, none) = (self.api, self.standard("None"));
        emit!(self, "impl {name} {{");
        for Accessor { name, description, function, strict_function, ty, base: base_type } in accessors {
            self.write_docs("    ", *description, &format!("The field `{name}`."));
            emit!(self, "    ///\n    /// `None` if the value is null or the field failed.");
            emit!(self, "    /// Fails if the field is not there, as when it was not selected.");
            let soft = format!("{}<{}>", self.standard("Option"), self.non_null_text(ty, base_type, Place::TopLevel));
            let strict = self.type_text(ty, base_type, Place::TopLevel);
            emit!(self, "    pub fn {function}(&self) -> {api}::Result<{soft}> {{");
            emit!(self, "        {base}.read(\"{name}\", {none})\n    }}");
            emit!(self, "    /// Like [`{function}`](Self::{function}), but gives the failure if there was one.");
            emit!(self, "    pub fn {strict_function}(&self) -> {api}::Result<{strict}> {{");
            emit!(self, "        {base}.read_or_throw(\"{name}\", {none})\n    }}");
        }
        emit!(self, "}}");
    }

    /// Opens the module with the markers for the fields of a type. Gives its name, and the names of
    /// the markers.
    fn write_field_module(&mut self, parent: &str, accessors: &[Accessor], is_output: bool) -> (String, Vec<String>) {
        let api = self.api;
        let module = self.modules[parent].clone();
        emit!(
            self,
            "/// Markers for the fields of [`{parent}`], which name a field in resolvers and selections.\n\
             pub mod {module} {{\n    {api}::graphql_fields! {{"
        );
        let mut scope = Scope::default();
        let markers = scope.add_all(accessors.iter().map(|accessor| accessor.name.as_str()), pascal_case);
        for (Accessor { name, ty, base, .. }, marker) in accessors.iter().zip(&markers) {
            emit!(self, "        /// The field `{name}` of [`{parent}`](super::{parent}).");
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
        }
        if is_output {
            emit!(self, "        /// The name of the object type, for selections.");
            emit!(self, "        pub {}: super::{parent}, \"__typename\";", scope.add("Typename".into()));
        }
        emit!(self, "    }}\n}}");
        (module, markers)
    }

    /// An implementation of a trait of `cortenql_module` with this body.
    fn write_impl(&mut self, trait_name: &str, name: &str, body: &str) {
        let api = self.api;
        let body = if body.is_empty() { "{}".to_owned() } else { format!("{{\n{body}\n}}") };
        emit!(self, "impl {api}::{trait_name} for {name} {body}");
    }

    /// An enum of the object types that implement the interface, with getters for the fields of the interface.
    fn write_interface(&mut self, ty: &ExtendedType, interface: &InterfaceType) -> Result<(), Throwable> {
        let fields: Vec<_> = interface.fields.values().filter(|field| self.is_usable(field)).collect();
        let accessors = self.output_accessors(ty, fields.into_iter().map(|field| &***field))?;

        let mut members = vec![];
        for object in self.schema.types.values().filter_map(ExtendedType::as_object) {
            if implements(&object.implements_interfaces, &interface.name) {
                members.push(&object.name);
            }
        }
        self.write_abstract_type(ty, "interface", &members, &accessors);
        Ok(())
    }

    /// An enum of the object types in the union. A union has no fields of its own.
    fn write_union(&mut self, ty: &ExtendedType, union: &UnionType) {
        let members: Vec<_> = union.members.iter().map(|member| &member.name).collect();
        self.write_abstract_type(ty, "union", &members, &[]);
    }

    /// What interfaces and unions have in common. `kind` says in the documentation which of them it is.
    fn write_abstract_type(&mut self, ty: &ExtendedType, kind: &str, members: &[&Name], accessors: &[Accessor]) {
        let api = self.api;
        let name = self.names[ty.name()].clone();
        emit!(self, "\n{api}::graphql_abstract! {{");
        self.write_docs(
            "    ",
            ty.description().map(|it| &**it),
            &format!("The {kind} `{}` of the schema.", ty.name()),
        );
        let members: Vec<_> = members.iter().map(|member| self.names[*member].as_str()).collect();
        let members = members.join(", ");
        emit!(self, "    pub enum {name} = \"{}\" {{ {members} }}\n}}", ty.name());
        if is_node(ty) {
            self.write_impl("reflect::NodeOutput", &name, "");
        }
        if !accessors.is_empty() {
            self.write_output_getters(&name, "self.base()", accessors);
        }
        self.write_field_module(&name, accessors, true);
    }

    /// An object type: the struct, its builder, the field markers, and what its resolvers need.
    fn write_object(&mut self, ty: &ExtendedType, object: &ObjectType) -> Result<(), Throwable> {
        let api = self.api;
        let name = self.names[&object.name].clone();
        let builder = self.scope.add(format!("{name}Builder"));
        let fields: Vec<_> = object.fields.values().filter(|field| self.is_usable(field)).collect();
        let accessors = self.output_accessors(ty, fields.iter().map(|field| &****field))?;
        emit!(self, "\n{api}::graphql_object! {{");
        self.write_docs("    ", object.description.as_deref(), &format!("The type `{}` of the schema.", object.name));
        emit!(self, "    pub struct {name} = \"{}\", {builder};\n}}", object.name);
        self.write_output_getters(&name, "self.0", &accessors);
        self.write_builder_setters(&builder, &accessors);
        self.write_object_traits(ty, object, &name, &builder, &accessors)?;
        let (module, markers) = self.write_field_module(&name, &accessors, true);
        let path = path_from_query_root(self.schema, object)?;
        for (field, marker) in fields.into_iter().zip(markers) {
            let marker = format!("{module}::{marker}");
            let is_object = self.schema.get_object(field.ty.inner_named_type()).is_some();
            let root_path = path.as_ref().filter(|_| is_object && !field.ty.is_list());
            let resolver = ResolverConfig::of(&field.directives);
            let arguments = if field.arguments.is_empty() {
                format!("{api}::input::NoArguments")
            } else {
                self.write_arguments(object, field)?
            };
            if let Some(path) = root_path {
                let path: Vec<_> = path.iter().chain([&field.name]).map(|name| format!("\"{name}\"")).collect();
                let body = format!(
                    "    type Arguments = {arguments};\n    const PATH: &'static [&'static str] = &[{}];",
                    path.join(", ")
                );
                self.write_impl("reflect::RootObjectField", &marker, &body);
            }
            if let Some(resolver) = resolver {
                self.write_resolver_field(object, field, &marker, &arguments, resolver)?;
            }
        }
        Ok(())
    }

    /// The traits that say what an object is: a node, a root type, an edge or a connection.
    fn write_object_traits(
        &mut self,
        ty: &ExtendedType,
        object: &ObjectType,
        name: &str,
        builder: &str,
        accessors: &[Accessor],
    ) -> Result<(), Throwable> {
        let api = self.api;
        if is_node(ty) {
            self.write_impl("reflect::NodeOutput", name, "");
            self.write_impl("reflect::NodeObject", name, "");
            if let Some(resolver) = ResolverConfig::of(&object.directives.0) {
                let body = format!("    const IS_SELECTIVE: bool = {};", resolver.is_selective);
                self.write_impl("resolver::ResolverNode", name, &body);
                let kind = if resolver.is_batching { "BatchedNode" } else { "UnbatchedNode" };
                self.write_impl(&format!("resolver::{kind}"), name, "");
                if resolver.is_selective {
                    self.write_impl("resolver::SelectiveNode", name, "");
                }
            }
        }
        let is_root = |root: &Option<ComponentName>| root.as_ref().is_some_and(|root| root.name == object.name);
        let (is_query, is_mutation) =
            (is_root(&self.schema.schema_definition.query), is_root(&self.schema.schema_definition.mutation));
        if is_query {
            self.write_impl("reflect::Query", name, "");
        }
        if is_mutation {
            self.write_impl("reflect::Mutation", name, "");
        }
        let find = |field: &str| accessors.iter().find(|accessor| accessor.name == field);
        if is_edge(object) {
            let node =
                find("node").ok_or_else(|| invalid(format!("@edge type {} has no `node` field.", object.name)))?;
            let node = self.non_null_text(node.ty, &node.base, Place::TopLevel);
            self.write_impl("reflect::Edge", name, &format!("    type Node = {node};"));
        }
        if is_connection(object) {
            let edges = find("edges").ok_or_else(|| {
                invalid(format!("Connection type '{}' has @connection directive but no edge type", object.name))
            })?;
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
        Ok(())
    }

    /// The traits of a field marker with `@resolver`, which decide the kind of resolver that fits it.
    fn write_resolver_field(
        &mut self,
        object: &ObjectType,
        field: &Node<FieldDefinition>,
        marker: &str,
        arguments: &str,
        resolver: ResolverConfig,
    ) -> Result<(), Throwable> {
        let coordinate = format!("{}.{}", object.name, field.name);
        let is_root = |root: &Option<ComponentName>| root.as_ref().is_some_and(|root| root.name == object.name);
        let is_subscription = is_root(&self.schema.schema_definition.subscription);
        if is_subscription || self.mutation_types.contains(&object.name) {
            // Running the resolver of a mutation again would repeat its side effects. That of a subscription runs once
            // for each client, before there is anything to select from.
            let kind = if is_subscription { "subscription" } else { "mutation" };
            for (name, is_set) in [("isSelective", resolver.is_selective), ("isBatching", resolver.is_batching)] {
                if is_set {
                    let place = at(field.location(), &self.schema.sources);
                    let message =
                        format!("@resolver({name}: true) is not supported on {kind} field {coordinate}{place}");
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
        self.write_impl("resolver::ResolverField", marker, &body);
        if is_subscription {
            self.write_impl("resolver::SubscriptionField", marker, "");
            return Ok(());
        }
        let is_mutation = self.mutation_types.contains(&object.name);
        let mut traits = vec![
            if resolver.is_batching { "BatchedField" } else { "UnbatchedField" },
            if is_mutation { "MutationField" } else { "HasObjectValue" },
        ];
        if resolver.is_selective {
            traits.push("SelectiveField");
        }
        for name in traits {
            self.write_impl(&format!("resolver::{name}"), marker, "");
        }
        Ok(())
    }

    /// A getter for each field of an input.
    fn write_input_getters(&mut self, name: &str, accessors: &[Accessor]) {
        let api = self.api;
        emit!(self, "impl {name} {{");
        for Accessor { name, description, function, ty, base, .. } in accessors {
            self.write_docs("    ", *description, &format!("The value of `{name}`."));
            let ty = self.type_text(ty, base, Place::TopLevel);
            emit!(self, "    pub fn {function}(&self) -> {api}::Result<{ty}> {{");
            emit!(self, "        self.0.read(\"{name}\")\n    }}");
        }
        emit!(self, "}}");
    }

    /// An input object type.
    fn write_input_object(&mut self, input: &InputObjectType) -> Result<(), Throwable> {
        let name = self.names[&input.name].clone();
        let accessors = self.input_accessors(Scope::default(), input.fields.values().map(|field| &***field))?;
        self.write_input(&name, &format!("\"{}\"", input.name), input.description.as_deref(), &accessors, "");
        Ok(())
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
        let builder = self.scope.add(format!("{name}Builder"));
        emit!(self, "\n{api}::graphql_input! {{");
        self.write_docs(
            "    ",
            description,
            &format!("The input type `{}` of the schema.", schema_name.trim_matches('"')),
        );
        emit!(self, "    pub struct {name} = {schema_name}, {builder}{arguments_of};\n}}");
        self.write_input_getters(name, accessors);
        self.write_builder_setters(&builder, accessors);
        self.write_field_module(name, accessors, false);
    }

    /// Generates the type for the arguments of a field, and gives its name.
    fn write_arguments(&mut self, object: &ObjectType, field: &FieldDefinition) -> Result<String, Throwable> {
        let name = self.arguments[&(object.name.clone(), field.name.clone())].clone();
        let mut scope = Scope::default();
        let result = self.schema.get_object(field.ty.inner_named_type());
        let is_for_pages = result.is_some_and(|result| is_connection(result))
            && field.arguments.iter().any(|argument| PAGE_ARGUMENTS.contains(&argument.name.as_str()));
        if is_for_pages {
            // Rust would call the getter in place of the function, and `validate()` would check nothing.
            for function in PAGE_FUNCTIONS {
                scope.add(function.into());
            }
        }
        let accessors = self.input_accessors(scope, field.arguments.iter().map(|argument: &Node<_>| &**argument))?;
        let description = format!("The arguments of `{}.{}`.", object.name, field.name);
        let schema_name = format!("\"{}_{}_Arguments\"", object.name, capitalized(&field.name));
        let arguments_of = format!(", arguments of \"{}\", \"{}\"", object.name, field.name);
        self.write_input(&name, &schema_name, Some(&description), &accessors, &arguments_of);
        if is_for_pages {
            self.write_page_arguments(&name, &accessors);
        }
        Ok(name)
    }

    /// Only for a field that has arguments for pages.
    fn write_page_arguments(&mut self, name: &str, accessors: &[Accessor]) {
        let api = self.api;
        let (some, none, ok) = (self.standard("Some"), self.standard("None"), self.standard("Ok"));
        let find = |argument: &str| accessors.iter().find(|accessor| accessor.name == argument);
        let is_forward = find("first").or(find("after")).is_some();
        let is_backward = find("last").or(find("before")).is_some();
        let (kind, arguments): (_, &[&str]) = match (is_forward, is_backward) {
            (true, true) => ("Multidirectional", &["first", "after", "last", "before"]),
            (true, false) => ("Forward", &["first", "after"]),
            _ => ("Backward", &["last", "before"]),
        };
        let arguments = arguments.iter().map(|argument| match find(argument) {
            Some(it) if it.ty.is_non_null() => format!("            {argument}: {some}(self.{}()?),\n", it.function),
            Some(it) => format!("            {argument}: self.{}()?,\n", it.function),
            None => format!("            {argument}: {none},\n"),
        });
        let body = format!(
            "    fn paging(&self) -> {api}::Result<{api}::input::Paging> {{\n        \
             {ok}({api}::input::Paging::{kind} {{\n{}        }})\n    }}",
            arguments.collect::<String>()
        );
        self.write_impl("input::ConnectionArguments", name, &body);
    }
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

/// All names of fields and arguments of a type, to see which standard names they hide.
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
