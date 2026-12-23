//! Resolvers for fields and nodes, and mutations.
use cortenql::prelude::*;
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use schema::*;

/// The schema of this tutorial.
pub const SCHEMA: &str = include_str!("../schemas/users.graphqls");
/// The Rust types that `build.rs` generates for the schema.
pub mod schema {
    include!(concat!(env!("OUT_DIR"), "/users.rs"));
}

/// Stands for a database. A resolver that needs it has it as a parameter.
#[derive(Default)]
pub struct Database {
    users: Mutex<BTreeMap<String, (String, String)>>,
}
impl Database {
    /// Adds a user and gives its ID, such as `user-1`.
    pub fn add(&self, firstname: &str, lastname: &str) -> String {
        let mut users = self.users.lock().unwrap();
        let id = format!("user-{}", users.len() + 1);
        users.insert(id.clone(), (firstname.to_owned(), lastname.to_owned()));
        id
    }
}

/// The tenant module of this tutorial. Its resolvers share the database.
pub fn module(database: Arc<Database>) -> Result<TenantModule> {
    tenant_module!("users", Services::default().with(database))
}

/// Called for every reference to a user.
#[resolver]
async fn user_node(ctx: NodeContext<User>, database: &Database) -> NodeResult<User> {
    let id = ctx.id().internal_id();
    let user = database.users.lock().unwrap().get(id).cloned();
    let (firstname, lastname) = user.ok_or_else(|| Throwable::message(format!("User not found: {id}")))?;
    User::builder(&ctx).id(ctx.id().clone()).firstname(firstname).lastname(lastname).build()
}

/// Refers to a user by its ID. The node resolver loads it.
#[resolver]
async fn user_by_id(ctx: FieldContext<query::User>) -> FieldResult<query::User> {
    ctx.node_ref(&GlobalID::new(ctx.arguments().id()?))
}

/// The field has an interface type, and gets one of the types that implement it.
#[resolver]
async fn first_person(ctx: FieldContext<query::Person>) -> FieldResult<query::Person> {
    Ok(ctx.node_ref::<User>(&GlobalID::new("user-1"))?.into())
}

/// Arguments that can be null are an `Option`.
#[resolver]
async fn user_from_arguments(ctx: FieldContext<query::UserWithArgs>) -> FieldResult<query::UserWithArgs> {
    User::builder(&ctx)
        .firstname(ctx.arguments().firstname()?.unwrap_or("DefaultFirst".into()))
        .lastname(ctx.arguments().lastname()?.unwrap_or("DefaultLast".into()))
        .build()
}

/// Needs other fields of the user, whether or not the client selects them.
#[resolver(object = "firstname lastname")]
async fn full_name(ctx: FieldContext<user::FullName>) -> FieldResult<user::FullName> {
    let user = ctx.object_value().await?;
    Ok(format!("{} {}", user.firstname_or_throw()?, user.lastname_or_throw()?))
}

/// A mutation that adds a user and refers to it.
#[resolver]
async fn create_user(
    ctx: FieldContext<mutation::CreateUser>,
    database: &Database,
) -> FieldResult<mutation::CreateUser> {
    let input = ctx.arguments().input()?;
    let id = database.add(&input.firstname()?, &input.lastname()?);
    ctx.node_ref(&GlobalID::new(id))
}

/// A mutation that gives null if there is no such user.
#[resolver]
async fn update_user(
    ctx: FieldContext<mutation::UpdateUser>,
    database: &Database,
) -> FieldResult<mutation::UpdateUser> {
    let (id, input) = (ctx.arguments().id()?, ctx.arguments().input()?);
    let names = (input.firstname()?, input.lastname()?);
    match database.users.lock().unwrap().get_mut(&id) {
        Some(user) => *user = names,
        None => return Ok(None),
    }
    ctx.node_ref(&GlobalID::new(id)).map(Some)
}
