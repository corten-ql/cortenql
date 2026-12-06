//! Resolvers for fields and nodes, and mutations.
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use schema::*;
use viaduct_tenant_api::global_id::GlobalID;
use viaduct_tenant_api::resolver::{FieldResolver, NodeResolver, Requirements};
use viaduct_tenant_api::resolver_context::{FieldContext, NodeContext};
use viaduct_tenant_api::{Result, Throwable};
use viaduct_tenant_runtime::tenant_module::TenantModule;

pub const SCHEMA: &str = include_str!("../schemas/users.graphqls");
pub mod schema {
    include!(concat!(env!("OUT_DIR"), "/users.rs"));
}

/// Stands for a database. Resolvers are ordinary values, so they get what they need as fields.
#[derive(Default)]
pub struct Database {
    users: Mutex<BTreeMap<String, (String, String)>>,
}
impl Database {
    pub fn add(&self, firstname: &str, lastname: &str) -> String {
        let mut users = self.users.lock().unwrap();
        let id = format!("user-{}", users.len() + 1);
        users.insert(id.clone(), (firstname.to_owned(), lastname.to_owned()));
        id
    }
}

pub fn module(database: Arc<Database>) -> TenantModule {
    TenantModule::new("users")
        .with_node::<User, _>(UserNode { database: database.clone() })
        .with_field::<query::User, _>(UserById)
        .with_field::<query::Person, _>(FirstPerson)
        .with_field::<query::UserWithArgs, _>(UserFromArguments)
        .with_field::<user::FullName, _>(FullName)
        .with_field::<mutation::CreateUser, _>(CreateUser { database: database.clone() })
        .with_field::<mutation::UpdateUser, _>(UpdateUser { database })
}

/// Called for every reference to a user.
struct UserNode {
    database: Arc<Database>,
}
impl NodeResolver<User> for UserNode {
    async fn resolve(&self, ctx: NodeContext<User>) -> Result<User> {
        let id = ctx.id().internal_id();
        let user = self.database.users.lock().unwrap().get(id).cloned();
        let (firstname, lastname) = user.ok_or_else(|| Throwable::message(format!("User not found: {id}")))?;
        User::builder(&ctx).id(ctx.id().clone()).firstname(firstname).lastname(lastname).build()
    }
}

struct UserById;
impl FieldResolver<query::User> for UserById {
    async fn resolve(&self, ctx: FieldContext<query::User>) -> Result<User> {
        ctx.node_ref(&GlobalID::new(ctx.arguments().id()?))
    }
}

/// The field has an interface type, and gets one of the types that implement it.
struct FirstPerson;
impl FieldResolver<query::Person> for FirstPerson {
    async fn resolve(&self, ctx: FieldContext<query::Person>) -> Result<Person> {
        Ok(ctx.node_ref::<User>(&GlobalID::new("user-1"))?.into())
    }
}

/// Arguments that can be null are an `Option`.
struct UserFromArguments;
impl FieldResolver<query::UserWithArgs> for UserFromArguments {
    async fn resolve(&self, ctx: FieldContext<query::UserWithArgs>) -> Result<User> {
        User::builder(&ctx)
            .firstname(ctx.arguments().firstname()?.unwrap_or("DefaultFirst".into()))
            .lastname(ctx.arguments().lastname()?.unwrap_or("DefaultLast".into()))
            .build()
    }
}

/// Needs other fields of the user, whether or not the client selects them.
struct FullName;
impl FieldResolver<user::FullName> for FullName {
    fn requires(&self) -> Requirements<viaduct_tenant_api::input::NoArguments> {
        Requirements::object("firstname lastname")
    }
    async fn resolve(&self, ctx: FieldContext<user::FullName>) -> Result<String> {
        let user = ctx.object_value().await?;
        Ok(format!("{} {}", user.firstname_or_throw()?, user.lastname_or_throw()?))
    }
}

struct CreateUser {
    database: Arc<Database>,
}
impl FieldResolver<mutation::CreateUser> for CreateUser {
    async fn resolve(&self, ctx: FieldContext<mutation::CreateUser>) -> Result<User> {
        let input = ctx.arguments().input()?;
        let id = self.database.add(&input.firstname()?, &input.lastname()?);
        ctx.node_ref(&GlobalID::new(id))
    }
}

struct UpdateUser {
    database: Arc<Database>,
}
impl FieldResolver<mutation::UpdateUser> for UpdateUser {
    async fn resolve(&self, ctx: FieldContext<mutation::UpdateUser>) -> Result<Option<User>> {
        let (id, input) = (ctx.arguments().id()?, ctx.arguments().input()?);
        let names = (input.firstname()?, input.lastname()?);
        match self.database.users.lock().unwrap().get_mut(&id) {
            Some(user) => *user = names,
            None => return Ok(None),
        }
        ctx.node_ref(&GlobalID::new(id)).map(Some)
    }
}
