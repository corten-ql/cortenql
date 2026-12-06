//! Derives the schema a caller may see from the full one.
//!
//! Upstream also accepts additional graphql-java visitors. Every caller passes an empty list,
//! so that parameter does not exist here.
use std::collections::BTreeSet;

use vd_shared_errors::throwable::{IllegalArgumentException, Throwable};

use crate::graph_ql_schema::{get_children_for_type, GraphQLSchema};
use crate::scope_directive_parser::{is_tenant_local_child, ScopeDirectiveParser};
use crate::scope_visitors::{
    traverse, FilterChildrenVisitor, FilterTenantLocalFieldsVisitor, SchemaTransformations, TypeRemovalVisitor,
    ValidateRequiredScopesVisitor, ValidateScopesVisitor,
};
use crate::transformations_visitor::transform_registry;

const BYPASS_POLICY_CHECK_DIRECTIVE: &str = "bypassPolicyCheck";

/// A non-empty set of scope IDs without the `*` wildcard.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ScopeSet(BTreeSet<String>);
impl ScopeSet {
    pub fn get(&self) -> &BTreeSet<String> {
        &self.0
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SchemaScopingMode {
    Unscoped,
    /// Holds all valid scopes.
    ScopeAware(ScopeSet),
}

impl SchemaScopingMode {
    pub fn scope_aware<S: Into<String>>(valid_scopes: impl IntoIterator<Item = S>) -> Result<Self, Throwable> {
        let scopes: BTreeSet<String> = valid_scopes.into_iter().map(Into::into).collect();
        require(!scopes.is_empty(), "Scope-aware schemas must declare at least one valid scope.")?;
        require(!scopes.contains("*"), "'*' is a wildcard in schema directives, not a valid scope ID.")?;
        Ok(Self::ScopeAware(ScopeSet(scopes)))
    }
}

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
    pub fn scoped<S: Into<String>>(scopes: impl IntoIterator<Item = S>) -> Result<Self, Throwable> {
        let scopes: BTreeSet<String> = scopes.into_iter().map(Into::into).collect();
        require(!scopes.is_empty(), "A scoped schema view must select at least one scope.")?;
        require(!scopes.contains("*"), "'*' is a schema directive wildcard, not a selectable scope ID.")?;
        Ok(Self::Scoped(ScopeSet(scopes)))
    }
}

fn require(condition: bool, message: &str) -> Result<(), Throwable> {
    if condition {
        Ok(())
    } else {
        Err(IllegalArgumentException::new(message).into())
    }
}

#[derive(Clone)]
pub struct ScopedGraphQLSchema {
    pub original: GraphQLSchema,
    pub filtered: GraphQLSchema,
}

pub struct ScopedSchemaBuilder {
    input_schema: GraphQLSchema,
    scoping_mode: SchemaScopingMode,
}

impl ScopedSchemaBuilder {
    pub fn new(input_schema: GraphQLSchema, scoping_mode: SchemaScopingMode) -> Self {
        Self { input_schema, scoping_mode }
    }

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

fn has_tenant_local_fields(schema: &GraphQLSchema) -> bool {
    schema.types.values().filter_map(get_children_for_type).flatten().any(|child| is_tenant_local_child(&child))
}
