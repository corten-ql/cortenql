//! Derives the schema a caller may see from the full one.
//!
//! [`ScopedSchemaBuilder`] is the entry point for `@scope`: given a [`SchemaView`] it runs the visitors of
//! `scope_visitors` over the schema, applies their result with `transformations_visitor`, and returns the
//! filtered schema next to the original.
//!
//! Upstream also accepts additional graphql-java visitors. Every caller passes an empty list,
//! so that parameter does not exist here.
use std::collections::BTreeSet;

use apollo_compiler::ast::InputValueDefinition;
use apollo_compiler::Node;
use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

use crate::graphql_schema::{get_children_for_type, GraphQLSchema, SchemaChild};
use crate::schema_scope_validation_error::SchemaScopeValidationError;
use crate::scope_directive_parser::{is_inaccessible_child, ScopeDirectiveParser};
use crate::scope_visitors::{
    traverse, FilterChildrenVisitor, FilterInaccessibleFieldsVisitor, SchemaTransformations, TypeRemovalVisitor,
    ValidateRequiredScopesVisitor, ValidateScopesVisitor,
};
use crate::transformations_visitor::transform_registry;

/// A non-empty set of scope IDs without the `*` wildcard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeSet(BTreeSet<String>);
impl ScopeSet {
    /// The scope IDs.
    pub fn get(&self) -> &BTreeSet<String> {
        &self.0
    }
}

/// Whether a schema uses `@scope` at all.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaScopingMode {
    /// The schema has no scopes. Only the full and base views can be built.
    Unscoped,
    /// Holds all valid scopes.
    ScopeAware(ScopeSet),
}

impl SchemaScopingMode {
    /// A scope-aware mode with the given valid scopes.
    ///
    /// Fails with an `IllegalArgumentException` when there are none or `*` is among them.
    pub fn scope_aware<S: Into<String>>(valid_scopes: impl IntoIterator<Item = S>) -> Result<Self, Throwable> {
        let scopes: BTreeSet<String> = valid_scopes.into_iter().map(Into::into).collect();
        require(!scopes.is_empty(), "Scope-aware schemas must declare at least one valid scope.")?;
        require(!scopes.contains("*"), "'*' is a wildcard in schema directives, not a valid scope ID.")?;
        Ok(Self::ScopeAware(ScopeSet(scopes)))
    }
}

/// Which part of a schema to build.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaView {
    /// Everything, for internal use.
    Full,
    /// Everything except inaccessible fields.
    Base,
    /// Only what the selected scopes contain.
    Scoped(ScopeSet),
}

impl SchemaView {
    /// A view of the given scopes.
    ///
    /// Fails with an `IllegalArgumentException` when there are none or `*` is among them.
    pub fn scoped<S: Into<String>>(scopes: impl IntoIterator<Item = S>) -> Result<Self, Throwable> {
        let scopes: BTreeSet<String> = scopes.into_iter().map(Into::into).collect();
        require(!scopes.is_empty(), "A scoped schema view must select at least one scope.")?;
        require(!scopes.contains("*"), "'*' is a schema directive wildcard, not a selectable scope ID.")?;
        Ok(Self::Scoped(ScopeSet(scopes)))
    }
}

/// An `IllegalArgumentException` with `message` unless `condition` holds.
fn require(condition: bool, message: &str) -> Result<(), Throwable> {
    if condition {
        Ok(())
    } else {
        Err(IllegalArgumentException::new(message).into())
    }
}

/// A schema view together with the schema it was derived from.
#[derive(Clone)]
pub struct ScopedGraphQLSchema {
    /// The input schema, unchanged.
    pub original: GraphQLSchema,
    /// The view. It is the same schema as `original` when the view removes nothing.
    pub filtered: GraphQLSchema,
}

/// Builds the views of one schema: full, base, or limited to a set of scopes.
pub struct ScopedSchemaBuilder {
    input_schema: GraphQLSchema,
    scoping_mode: SchemaScopingMode,
}

impl ScopedSchemaBuilder {
    /// A builder for views of `input_schema`. `scoping_mode` says which scopes its `@scope` directives may name.
    pub fn new(input_schema: GraphQLSchema, scoping_mode: SchemaScopingMode) -> Self {
        Self { input_schema, scoping_mode }
    }

    /// Builds `view`.
    ///
    /// The full view is the input schema; with a scope-aware mode the root types are first checked to declare
    /// their scopes. The base view drops inaccessible fields and the types that are left with nothing useful.
    /// A scoped view keeps only the members in the selected scopes, again without inaccessible fields.
    ///
    /// Fails with an `IllegalArgumentException` for a scoped view of an unscoped schema or of scopes that are
    /// not valid, with a `SchemaScopeValidationError` when `@scope` is used incorrectly or the view hides an input
    /// that is required, and with a
    /// `SchemaProblem` when what is left is not a valid schema.
    pub fn build(&self, view: &SchemaView) -> Result<ScopedGraphQLSchema, Throwable> {
        self.build_view(view, false)
    }

    /// A scoped view that keeps the inaccessible fields of those scopes.
    #[cfg(test)]
    pub(crate) fn build_scoped_full<S: Into<String>>(
        &self,
        scopes: impl IntoIterator<Item = S>,
    ) -> Result<ScopedGraphQLSchema, Throwable> {
        self.build_view(&SchemaView::scoped(scopes)?, true)
    }

    /// Builds `view`. With `include_internal`, inaccessible fields of the selected scopes are kept.
    fn build_view(&self, view: &SchemaView, include_internal: bool) -> Result<ScopedGraphQLSchema, Throwable> {
        let schema = &self.input_schema;
        let unchanged = || ScopedGraphQLSchema { original: schema.clone(), filtered: schema.clone() };
        let mut changes = SchemaTransformations::unchanged(schema);
        match view {
            SchemaView::Full => {
                if let SchemaScopingMode::ScopeAware(valid) = &self.scoping_mode {
                    let parser = ScopeDirectiveParser::new(schema, valid.get());
                    traverse(schema, &mut changes, &mut [&mut ValidateRequiredScopesVisitor(&parser)])?;
                }
                return Ok(unchanged());
            }
            SchemaView::Base if !has_inaccessible_fields(schema) => return Ok(unchanged()),
            SchemaView::Base => {
                traverse(schema, &mut changes, &mut [&mut FilterInaccessibleFieldsVisitor, &mut TypeRemovalVisitor])?;
            }
            SchemaView::Scoped(scopes) => {
                let valid_scopes = self.require_scope_aware(scopes)?;
                let parser = ScopeDirectiveParser::new(schema, valid_scopes);
                let mut validate = ValidateScopesVisitor { schema, valid_scopes, scope_directive_parser: &parser };
                let mut filter = FilterChildrenVisitor {
                    applied_scopes: scopes.get(),
                    metadata: &|name| parser.metadata_for_type(name),
                    include_inaccessible_fields: include_internal,
                };
                traverse(schema, &mut changes, &mut [&mut validate, &mut filter, &mut TypeRemovalVisitor])?;
            }
        }
        let filtered = GraphQLSchema::make_view(transform_registry(schema.registry(), &changes))?;
        check_required_inputs(schema, &filtered, view)?;
        Ok(ScopedGraphQLSchema { original: schema.clone(), filtered })
    }

    /// The valid scopes, if the schema has any and they include all of `scopes`.
    fn require_scope_aware(&self, scopes: &ScopeSet) -> Result<&BTreeSet<String>, Throwable> {
        let SchemaScopingMode::ScopeAware(valid) = &self.scoping_mode else {
            let message = "Cannot build a scoped schema view from an unscoped schema.";
            return Err(IllegalArgumentException::new(message).into());
        };
        let unknown: Vec<&str> = scopes.get().difference(valid.get()).map(String::as_str).collect();
        require(unknown.is_empty(), &format!("Scoped schema view contains unknown scopes: [{}].", unknown.join(", ")))?;
        Ok(valid.get())
    }
}

/// Fails if the view hides an argument or an input field that is required. Nobody who has the view could use the field or
/// the input object, and the error for a request would give away what is hidden.
fn check_required_inputs(full: &GraphQLSchema, visible: &GraphQLSchema, view: &SchemaView) -> Result<(), Throwable> {
    let error = |input: &Node<InputValueDefinition>, owner: String, what: &str| -> Throwable {
        let clients = match view {
            SchemaView::Scoped(scopes) => {
                let scopes: Vec<_> = scopes.get().iter().map(|scope| format!("'{scope}'")).collect();
                format!("Clients with the scopes {}", scopes.join(", "))
            }
            SchemaView::Full | SchemaView::Base => "Clients".to_owned(),
        };
        let message = format!(
            "{clients} can see {owner} but not its required {what} '{}', so they could never use it. Hide {owner} from \
             them too, or let the {what} be null or have a default value.",
            input.name
        );
        SchemaScopeValidationError::new(message, full.registry().source_location(input.location())).into()
    };
    for (type_name, ty) in &visible.types {
        let Some(members) = get_children_for_type(ty) else { continue };
        for member in members {
            let SchemaChild::Field(field) = member else { continue };
            let Ok(definition) = full.type_field(type_name, &field.name) else { continue };
            let is_hidden = |argument: &&Node<InputValueDefinition>| field.argument_by_name(&argument.name).is_none();
            if let Some(hidden) = definition.arguments.iter().filter(is_hidden).find(|argument| argument.is_required())
            {
                return Err(error(hidden, format!("the field '{type_name}.{}'", field.name), "argument"));
            }
        }
        let (Some(input), Some(definition)) = (ty.as_input_object(), full.get_input_object(type_name)) else {
            continue;
        };
        let mut hidden = definition.fields.values().filter(|field| !input.fields.contains_key(&field.name));
        if let Some(hidden) = hidden.find(|field| field.is_required()) {
            return Err(error(hidden, format!("the input type '{type_name}'"), "field"));
        }
    }
    Ok(())
}

/// Whether any type has an inaccessible field. Without one the base view is the input schema.
fn has_inaccessible_fields(schema: &GraphQLSchema) -> bool {
    schema.types.values().filter_map(get_children_for_type).flatten().any(|child| is_inaccessible_child(&child))
}
