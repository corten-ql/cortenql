//! The page about modules. In a real service, both modules are crates.
use cortenql::prelude::*;

/// The module of the team that owns the books.
// ANCHOR: books
pub mod books {
    use cortenql::prelude::*;

    mod generated {
        cortenql::schema!("schemas/modules_books.graphqls");
    }
    use generated::query;

    /// What the host gets to see of this module.
    pub fn module() -> Result<Module> {
        Ok(Module::new(generated::SDL, resolvers!("books")?))
    }

    #[resolver]
    async fn book_of_the_week(_: FieldContext<query::BookOfTheWeek>) -> FieldResult<query::BookOfTheWeek> {
        Ok("Tides".into())
    }
}
// ANCHOR_END: books

/// The module of the team that organizes readings.
pub mod events {
    use cortenql::prelude::*;

    mod generated {
        cortenql::schema!("schemas/modules_events.graphqls");
    }
    use generated::query;

    /// What the host gets to see of this module.
    pub fn module() -> Result<Module> {
        Ok(Module::new(generated::SDL, resolvers!("events")?))
    }

    #[resolver]
    async fn next_reading(_: FieldContext<query::NextReading>) -> FieldResult<query::NextReading> {
        Ok("Friday, 7 pm".into())
    }
}

// ANCHOR: host
/// The host lists the modules that it serves.
pub async fn service() -> Result<CortenQL> {
    compose([books::module()?, events::module()?])?.build().await
}
// ANCHOR_END: host

/// The same service without the events.
pub async fn books_only() -> Result<CortenQL> {
    compose([books::module()?])?.build().await
}
