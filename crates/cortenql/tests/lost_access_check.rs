//! An access check that no module collects. It has a file of its own, because no service of the program starts with it.
use cortenql::prelude::*;
use schema::query;

mod schema {
    cortenql::schema!("tests/schema/access.graphqls");
}

mod diaries {
    pub fn module() -> cortenql::Result<cortenql::Resolvers> {
        cortenql::resolvers!("diaries")
    }
}

/// Next to the module and not in it.
#[access_check]
async fn lost(_: FieldCheckContext<query::Diary>) -> Result<()> {
    Err(Error::message("Nobody may read it"))
}

#[test]
fn a_check_outside_every_module_is_an_error() {
    let message = diaries::module().err().unwrap().to_string();
    assert!(message.contains("#[access_check] in cortenql@"), "{message}");
    assert!(message.contains("::lost_access_check, which is outside every module"), "{message}");
}
