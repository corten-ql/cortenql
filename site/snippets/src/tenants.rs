//! The page about tenants. In a real service, both modules are crates.
use cortenql::prelude::*;

/// The tenant of the team that owns the books.
// ANCHOR: books
pub mod books {
    use cortenql::prelude::*;

    mod generated {
        cortenql::schema!("schemas/tenants_books.graphqls");
    }
    use generated::query;

    /// What the host gets to see of this tenant.
    pub fn tenant() -> Result<Tenant> {
        Ok(Tenant::new(generated::SDL, tenant_module!("books")?))
    }

    struct BookOfTheWeek;

    #[resolver]
    impl FieldResolver<query::BookOfTheWeek> for BookOfTheWeek {
        async fn resolve(&self, _: FieldContext<query::BookOfTheWeek>) -> Result<String> {
            Ok("Tides".into())
        }
    }
}
// ANCHOR_END: books

/// The tenant of the team that organizes readings.
pub mod events {
    use cortenql::prelude::*;

    mod generated {
        cortenql::schema!("schemas/tenants_events.graphqls");
    }
    use generated::query;

    /// What the host gets to see of this tenant.
    pub fn tenant() -> Result<Tenant> {
        Ok(Tenant::new(generated::SDL, tenant_module!("events")?))
    }

    struct NextReading;

    #[resolver]
    impl FieldResolver<query::NextReading> for NextReading {
        async fn resolve(&self, _: FieldContext<query::NextReading>) -> Result<String> {
            Ok("Friday, 7 pm".into())
        }
    }
}

// ANCHOR: host
/// The host lists the tenants that it serves.
pub async fn service() -> Result<CortenQL> {
    compose([books::tenant()?, events::tenant()?])?.build().await
}
// ANCHOR_END: host

/// The same service without the events.
pub async fn books_only() -> Result<CortenQL> {
    compose([books::tenant()?])?.build().await
}
