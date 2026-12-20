//! Derives the schema a caller may see from the full one.
//!
//! [`ScopedSchemaBuilder`] is the entry point for `@scope`: given a [`SchemaView`] it runs the visitors of
//! `scope_visitors` over the schema, applies their result with `transformations_visitor`, and returns the
//! filtered schema next to the original.
//!
//! Upstream also accepts additional graphql-java visitors. Every caller passes an empty list,
//! so that parameter does not exist here.
use std::collections::BTreeSet;

use cortenql_errors::throwable::{IllegalArgumentException, Throwable};

use crate::graphql_schema::{get_children_for_type, GraphQLSchema};
use crate::scope_directive_parser::{is_tenant_local_child, ScopeDirectiveParser};
use crate::scope_visitors::{
    traverse, FilterChildrenVisitor, FilterTenantLocalFieldsVisitor, SchemaTransformations, TypeRemovalVisitor,
    ValidateRequiredScopesVisitor, ValidateScopesVisitor,
};
use crate::transformations_visitor::transform_registry;

/// A directive whose definition is hidden from every view except the full one.
const BYPASS_POLICY_CHECK_DIRECTIVE: &str = "bypassPolicyCheck";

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
    /// Everything except tenant-local fields.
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
    /// their scopes. The base view drops tenant-local fields and the types that are left with nothing useful.
    /// A scoped view keeps only the members in the selected scopes, again without tenant-local fields. The base
    /// and scoped views also hide the definition of `@bypassPolicyCheck`.
    ///
    /// Fails with an `IllegalArgumentException` for a scoped view of an unscoped schema or of scopes that are
    /// not valid, with a `SchemaScopeValidationError` when `@scope` is used incorrectly, and with a
    /// `SchemaProblem` when what is left is not a valid schema.
    pub fn build(&self, view: &SchemaView) -> Result<ScopedGraphQLSchema, Throwable> {
        self.build_view(view, false)
    }

    /// A scoped view that keeps the tenant-local fields and internal directives of those scopes.
    #[cfg(test)]
    pub(crate) fn build_scoped_full<S: Into<String>>(
        &self,
        scopes: impl IntoIterator<Item = S>,
    ) -> Result<ScopedGraphQLSchema, Throwable> {
        self.build_view(&SchemaView::scoped(scopes)?, true)
    }

    /// Builds `view`. With `include_internal`, tenant-local fields of the selected scopes and
    /// `@bypassPolicyCheck` are kept.
    fn build_view(&self, view: &SchemaView, include_internal: bool) -> Result<ScopedGraphQLSchema, Throwable> {
        let schema = &self.input_schema;
        let mut changes = SchemaTransformations::unchanged(schema);
        let filters_types = match view {
            SchemaView::Full => {
                if let SchemaScopingMode::ScopeAware(valid) = &self.scoping_mode {
                    let parser = ScopeDirectiveParser::new(schema, valid.get());
                    traverse(schema, &mut changes, &mut [&mut ValidateRequiredScopesVisitor(&parser)])?;
                }
                false
            }
            SchemaView::Base if !has_tenant_local_fields(schema) => false,
            SchemaView::Base => {
                traverse(schema, &mut changes, &mut [&mut FilterTenantLocalFieldsVisitor, &mut TypeRemovalVisitor])?;
                true
            }
            SchemaView::Scoped(scopes) => {
                let valid_scopes = self.require_scope_aware(scopes)?;
                let parser = ScopeDirectiveParser::new(schema, valid_scopes);
                let mut validate = ValidateScopesVisitor { schema, valid_scopes, scope_directive_parser: &parser };
                let mut filter = FilterChildrenVisitor {
                    applied_scopes: scopes.get(),
                    metadata: &|name| parser.metadata_for_type(name),
                    include_tenant_local_fields: include_internal,
                };
                traverse(schema, &mut changes, &mut [&mut validate, &mut filter, &mut TypeRemovalVisitor])?;
                true
            }
        };

        let hides_directive = !include_internal
            && *view != SchemaView::Full
            && schema.registry().directive_definition(BYPASS_POLICY_CHECK_DIRECTIVE).is_some();
        if !filters_types && !hides_directive {
            return Ok(ScopedGraphQLSchema { original: schema.clone(), filtered: schema.clone() });
        }
        let mut registry = match filters_types {
            true => transform_registry(schema.registry(), &changes),
            false => schema.registry().clone(),
        };
        if hides_directive {
            registry.retain_directive_definitions(|d| d.name != BYPASS_POLICY_CHECK_DIRECTIVE);
        }
        let filtered = GraphQLSchema::make_unexecutable_schema(registry)?;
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

/// Whether any type has a tenant-local field. Without one the base view is the input schema.
fn has_tenant_local_fields(schema: &GraphQLSchema) -> bool {
    schema.types.values().filter_map(get_children_for_type).flatten().any(|child| is_tenant_local_child(&child))
}
