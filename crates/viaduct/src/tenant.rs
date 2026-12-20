//! Tenants that bring their schema with their resolvers, and the service that is composed of them.
//!
//! There are two ways to put a service together:
//!
//! - **Independent tenants.** Each tenant crate has its own schema files and calls [`schema!`](crate::schema)
//!   for them. Its entry point gives a [`Tenant`], and the host calls [`compose`] with the tenants it wants.
//!   Leaving a tenant out removes its fields and its resolvers together.
//! - **A shared schema.** Types of several tenants refer to each other, so one crate generates the types for
//!   the whole schema once. The host sets that schema on [`StandardViaduct::builder`] and gives it the modules
//!   with [`load_modules`]. [`compose`] is not used, since it would add the shared schema once per tenant.
use std::collections::HashSet;

use cortenql_errors::throwable::IllegalArgumentException;
use cortenql_service::builder::Builder;

use crate::{load_modules, Result, SchemaConfiguration, StandardViaduct, TenantModule};

/// A tenant that supplies its own schema and resolvers to the host.
///
/// ```ignore
/// mod generated {
///     cortenql::schema!("schema/query.graphqls");
/// }
///
/// pub fn module() -> cortenql::Result<cortenql::Tenant> {
///     Ok(cortenql::Tenant::new(generated::SDL, cortenql::tenant_module!("characters")?))
/// }
/// ```
pub struct Tenant {
    sdl: &'static str,
    module: TenantModule,
}

impl Tenant {
    /// Pairs the `SDL` of [`schema!`](crate::schema) with the module of [`tenant_module!`](macro@crate::tenant_module).
    ///
    /// The name of the module is the identity of the tenant: [`compose`] refuses two tenants with one name.
    pub fn new(sdl: &'static str, module: TenantModule) -> Self {
        Self { sdl, module }
    }

    /// The name of the tenant, which is the name of its module.
    pub fn name(&self) -> &str {
        self.module.name()
    }

    /// The schema of the tenant, without Cortenql's own definitions.
    pub fn sdl(&self) -> &'static str {
        self.sdl
    }
}

/// Starts a service of self-contained tenants.
///
/// The schema is the SDL of the tenants in the given order, and the resolvers are those of their modules, in
/// the same order. The result is the builder of [`StandardViaduct`], so settings such as
/// `with_mat_settings` or instrumentation can follow before `build()`. Calling `with_schema_configuration` on
/// it replaces the composed schema.
///
/// Fails if two tenants have the same name, with that name in the message, and if a module has two resolvers
/// for one field or node. What needs the whole schema is found by `build()`: a definition that two tenants
/// both have, a field that two tenants both resolve, and a field with `@resolver` that nobody resolves.
///
/// ```ignore
/// let service = compose([characters::module()?, planets::module()?])?.build().await?;
/// ```
pub fn compose(tenants: impl IntoIterator<Item = Tenant>) -> Result<Builder> {
    let (schema, modules) = combine(tenants)?;
    Ok(StandardViaduct::builder()
        .with_schema_configuration(SchemaConfiguration::from_sdl(schema))
        .with_modules(load_modules(modules)?))
}

/// The schema and the modules of the tenants, in their order.
fn combine(tenants: impl IntoIterator<Item = Tenant>) -> Result<(String, Vec<TenantModule>)> {
    let mut schema = String::new();
    let mut modules = Vec::new();
    let mut names = HashSet::new();
    for tenant in tenants {
        if !names.insert(tenant.name().to_owned()) {
            let message = format!(
                "Tenant '{}' is composed more than once: each tenant needs a name of its own in tenant_module!",
                tenant.name()
            );
            return Err(IllegalArgumentException(message).into());
        }
        schema.push_str(tenant.sdl);
        schema.push('\n');
        modules.push(tenant.module);
    }
    Ok((schema, modules))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tenant(name: &str, sdl: &'static str) -> Tenant {
        Tenant::new(sdl, TenantModule::new(name))
    }

    #[test]
    fn schemas_and_modules_keep_the_order_of_the_tenants() {
        // The first schema ends with a comment and no line break.
        let (schema, modules) =
            combine([tenant("b", "type B { b: Int }\n# b"), tenant("a", "type A { a: Int }")]).unwrap();
        assert_eq!("type B { b: Int }\n# b\ntype A { a: Int }\n", schema);
        assert_eq!(vec!["b", "a"], modules.iter().map(TenantModule::name).collect::<Vec<_>>());
    }

    #[test]
    fn a_tenant_cannot_be_there_twice() {
        let error = combine([tenant("films", ""), tenant("planets", ""), tenant("films", "")]).err().unwrap();
        assert!(error.to_string().contains("Tenant 'films' is composed more than once"), "{error}");
        assert!(compose([tenant("films", ""), tenant("films", "")]).is_err());
    }
}
