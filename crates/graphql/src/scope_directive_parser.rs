//! Reads `@scope` from the definition and extensions of a type.
//!
//! [`ScopeDirectiveParser`] works on the registry of a [`GraphQLSchema`], because only there are extensions
//! still separate from the type they extend. Its [`ElementScopeMetadata`] says which members of a type are in
//! which scope; the visitors in `scope_visitors` filter and validate with it.
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::rc::Rc;

use apollo_compiler::ast::{Definition, FieldDefinition};
use cortenql_errors::throwable::Throwable;

use crate::default_schema_factory::DefaultDirective;
use crate::graphql_schema::{get_children_for_type, ChildKey, GraphQLSchema, SchemaChild};
use crate::schema_scope_validation_error::SchemaScopeValidationError;

const SCOPE: &str = "scope";
const SCOPED_TO_ARG: &str = "to";
const WILDCARD_SCOPE: &str = "*";
/// Fields of this scalar type are treated like `@tenantLocal` fields.
const BACKING_DATA_SCALAR_NAME: &str = "BackingData";

/// Which members of a type belong to each of its scopes.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ElementScopeMetadata {
    /// The type these scopes belong to.
    pub type_name: String,
    /// For each scope of the type, the ordinary members visible in it. Every scope of the type has an entry,
    /// also when it has no members.
    pub elements_for_scopes: BTreeMap<String, Vec<ChildKey>>,
    /// Members that only the tenant itself sees, kept apart from the ordinary ones.
    pub tenant_local_elements_for_scopes: BTreeMap<String, Vec<ChildKey>>,
}

impl ElementScopeMetadata {
    /// The scopes the type itself is in: those of the `@scope` on its base definition.
    pub fn scopes_for_type(&self) -> BTreeSet<&str> {
        self.elements_for_scopes.keys().map(String::as_str).collect()
    }
}

/// Fields marked `@tenantLocal` or `@parent`, or holding backing data.
pub fn is_tenant_local_equivalent_field(field: &FieldDefinition) -> bool {
    field.directives.has(DefaultDirective::TenantLocal.directive_name())
        || field.directives.has(DefaultDirective::Parent.directive_name())
        || field.ty.inner_named_type() == BACKING_DATA_SCALAR_NAME
}

/// Whether a member is a field for which [`is_tenant_local_equivalent_field`] holds.
pub(crate) fn is_tenant_local_child(child: &SchemaChild) -> bool {
    matches!(child, SchemaChild::Field(field) if is_tenant_local_equivalent_field(field))
}

/// Reads and checks the `@scope` directives of the types of one schema.
///
/// The scopes of a type come from the `@scope` on its base definition, where `*` stands for every valid
/// scope. Members of the base definition are in all of those scopes. Members of an extension are in the
/// scopes of the `@scope` on that extension, which must be among those of the type. Results are memoized
/// per type name for the lifetime of the parser.
pub struct ScopeDirectiveParser<'a> {
    schema: &'a GraphQLSchema,
    valid_scope_names: &'a BTreeSet<String>,
    /// The metadata read so far, by type name.
    memoized_metadata: RefCell<HashMap<String, Rc<ElementScopeMetadata>>>,
}

impl<'a> ScopeDirectiveParser<'a> {
    /// A parser for `schema`. `valid_scope_names` are the scopes a `@scope` directive may name.
    pub fn new(schema: &'a GraphQLSchema, valid_scope_names: &'a BTreeSet<String>) -> Self {
        Self { schema, valid_scope_names, memoized_metadata: RefCell::default() }
    }

    /// The scopes of a type, after checking that it shares one with every type it refers to.
    /// `None` for scalars, which cannot be scoped.
    ///
    /// Fails with a `SchemaScopeValidationError` when the type or one it refers to has no `@scope`, when a
    /// directive is malformed, names an unknown scope or repeats one, when an extension uses a scope its type
    /// does not declare, or when the type shares no scope with a type it refers to. References from
    /// tenant-local fields and to scalars are not checked.
    pub fn metadata_for_type(&self, name: &str) -> Result<Option<Rc<ElementScopeMetadata>>, Throwable> {
        let Some(children) = self.schema.types.get(name).and_then(get_children_for_type) else {
            return Ok(None);
        };
        let metadata = self.metadata_without_validation(name)?;
        for child in children.iter().filter(|child| !is_tenant_local_child(child)) {
            let Some(referenced) = child.referenced_type() else { continue };
            if self.schema.types.get(referenced).is_none_or(|t| t.is_scalar()) {
                continue;
            }
            let referenced_metadata = self.metadata_without_validation(referenced)?;
            if metadata.scopes_for_type().is_disjoint(&referenced_metadata.scopes_for_type()) {
                return Err(self.error(
                    format!(
                        "Type '{name}' references type '{referenced}', but they do not have any \
                         scopes in common. Therefore, the field or member that references this type reference would \
                         never be visible in any scope. Please ensure that '{name}' and \
                         '{referenced}' share at least one scope, or remove the reference."
                    ),
                    self.schema.registry().get_type(name),
                ));
            }
        }
        Ok(Some(metadata))
    }

    /// The memoized scopes of a type, without the check against the types it refers to.
    fn metadata_without_validation(&self, name: &str) -> Result<Rc<ElementScopeMetadata>, Throwable> {
        if let Some(metadata) = self.memoized_metadata.borrow().get(name) {
            return Ok(metadata.clone());
        }
        let metadata = Rc::new(self.read_metadata(name)?);
        self.memoized_metadata.borrow_mut().insert(name.to_owned(), metadata.clone());
        Ok(metadata)
    }

    /// Reads the scopes of a type from its definition and extensions. An extension with neither `@scope` nor
    /// ordinary members is ignored. The type must have a definition in the registry.
    fn read_metadata(&self, name: &str) -> Result<ElementScopeMetadata, Throwable> {
        let registry = self.schema.registry();
        let definition = registry.get_type(name).expect("schema types have a definition");
        let extensions = registry.type_extensions(name);
        if !std::iter::once(definition).chain(extensions).any(|d| d.directives().has(SCOPE)) {
            return Err(self.error(
                format!("No scope directive found for element with name: {name}. Please apply proper scopes to it."),
                Some(definition),
            ));
        }
        let scopes_for_type = self.scopes_from_directive(definition)?;
        let (tenant_local, ordinary) = partition_members(definition);
        let for_every_scope = |members: &[ChildKey]| -> BTreeMap<String, Vec<ChildKey>> {
            scopes_for_type.iter().map(|scope| (scope.clone(), members.to_vec())).collect()
        };
        let mut ordinary_by_scope = for_every_scope(&ordinary);
        let mut tenant_local_by_scope = for_every_scope(&tenant_local);
        for extension in extensions {
            let (tenant_local, ordinary) = partition_members(extension);
            if ordinary.is_empty() && !extension.directives().has(SCOPE) {
                continue;
            }
            let scopes = self.scopes_from_directive(extension)?;
            let undeclared: Vec<&str> = scopes.difference(&scopes_for_type).map(String::as_str).collect();
            if !undeclared.is_empty() {
                return Err(self.error(
                    format!(
                        "The following scope(s) need to be defined in the root definition for type '{name}': [{}]",
                        undeclared.join(", ")
                    ),
                    Some(extension),
                ));
            }
            for scope in &scopes {
                ordinary_by_scope.entry(scope.clone()).or_default().extend_from_slice(&ordinary);
                tenant_local_by_scope.entry(scope.clone()).or_default().extend_from_slice(&tenant_local);
            }
        }
        Ok(ElementScopeMetadata {
            type_name: name.to_owned(),
            elements_for_scopes: ordinary_by_scope,
            tenant_local_elements_for_scopes: tenant_local_by_scope,
        })
    }

    /// The scopes named by the single `@scope` directive on `node`, with `*` expanded to all valid scopes.
    fn scopes_from_directive(&self, node: &Definition) -> Result<BTreeSet<String>, Throwable> {
        let fail = |message: String| Err(self.error(message, Some(node)));
        let mut directives = node.directives().get_all(SCOPE);
        let Some(directive) = directives.next() else {
            return fail(format!("No scope directives found from node: '{node}'"));
        };
        if directives.next().is_some() {
            return fail("The scopes directive should not be repeated. Found multiple instances on node.".to_owned());
        }
        let must_be_strings = format!("@{SCOPE}'s '{SCOPED_TO_ARG}' argument must be passed an array of strings.");
        let Some(values) = directive.specified_argument_by_name(SCOPED_TO_ARG).and_then(|v| v.as_list()) else {
            return fail(must_be_strings);
        };
        let mut scopes = Vec::with_capacity(values.len());
        for value in values {
            match value.as_str() {
                Some(scope) => scopes.push(scope),
                None => return fail(format!("{must_be_strings} '{value}' is not a StringValue.")),
            }
        }
        for scope in &scopes {
            if *scope != WILDCARD_SCOPE && !self.valid_scope_names.contains(*scope) {
                return fail(format!("'{scope}' is not a valid scope name."));
            }
            if scopes.iter().filter(|s| *s == scope).count() > 1 {
                return fail(format!(
                    "'{scope}' is specified more than once. Specify scopes only once when listing them in the \
                     '{SCOPED_TO_ARG}' argument."
                ));
            }
        }
        if scopes == [WILDCARD_SCOPE] {
            return Ok(self.valid_scope_names.clone());
        }
        if scopes.contains(&WILDCARD_SCOPE) {
            return fail(
                "Cannot specify specific scopes and wildcard scope ('*') together. Please specify either specific \
                 scopes or the wildcard scope."
                    .to_owned(),
            );
        }
        Ok(scopes.into_iter().map(str::to_owned).collect())
    }

    /// A `SchemaScopeValidationError` located at `node`.
    fn error(&self, message: String, node: Option<&Definition>) -> Throwable {
        let location = self.schema.registry().source_location(node.and_then(Definition::location));
        SchemaScopeValidationError::new(message, location).into()
    }
}

/// Tenant-local members first, ordinary ones second.
fn partition_members(node: &Definition) -> (Vec<ChildKey>, Vec<ChildKey>) {
    let (tenant_local, ordinary): (Vec<_>, Vec<_>) = members(node).into_iter().partition(is_tenant_local_child);
    let keys = |children: Vec<SchemaChild>| children.iter().map(SchemaChild::key).collect();
    (keys(tenant_local), keys(ordinary))
}

/// The members a single definition or extension declares.
pub(crate) fn members(node: &Definition) -> Vec<SchemaChild> {
    macro_rules! implementing {
        ($d:expr) => {{
            let fields = $d.fields.iter().cloned().map(SchemaChild::Field);
            fields.chain($d.implements_interfaces.iter().cloned().map(SchemaChild::Interface)).collect()
        }};
    }
    match node {
        Definition::ObjectTypeDefinition(d) => implementing!(d),
        Definition::ObjectTypeExtension(d) => implementing!(d),
        Definition::InterfaceTypeDefinition(d) => implementing!(d),
        Definition::InterfaceTypeExtension(d) => implementing!(d),
        Definition::InputObjectTypeDefinition(d) => d.fields.iter().cloned().map(SchemaChild::InputField).collect(),
        Definition::InputObjectTypeExtension(d) => d.fields.iter().cloned().map(SchemaChild::InputField).collect(),
        Definition::EnumTypeDefinition(d) => d.values.iter().cloned().map(SchemaChild::EnumValue).collect(),
        Definition::EnumTypeExtension(d) => d.values.iter().cloned().map(SchemaChild::EnumValue).collect(),
        Definition::UnionTypeDefinition(d) => d.members.iter().cloned().map(SchemaChild::UnionMember).collect(),
        Definition::UnionTypeExtension(d) => d.members.iter().cloned().map(SchemaChild::UnionMember).collect(),
        _ => Vec::new(),
    }
}
