mod generated;

use cortenql::prelude::*;

use generated::query;

struct Lookup;

#[resolver]
impl FieldResolver<query::Planet> for Lookup {
    async fn resolve(&self, _: FieldContext<query::Planet>) -> Result<String> {
        Ok("Alderaan".into())
    }
}

pub fn module() -> Result<Tenant> {
    Ok(Tenant::new(generated::SDL, tenant_module!("planets")?))
}
