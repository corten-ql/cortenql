mod generated;

use cortenql::prelude::*;

use generated::query;

struct Lookup;

#[resolver]
impl FieldResolver<query::Hero> for Lookup {
    async fn resolve(&self, _: FieldContext<query::Hero>) -> Result<String> {
        Ok("Leia".into())
    }
}

pub fn module() -> Result<Tenant> {
    Ok(Tenant::new(generated::SDL, tenant_module!("characters")?))
}
