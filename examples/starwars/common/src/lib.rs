//! Shared types for the two halves of the Star Wars graph.

pub mod common;

/// Private GraphQL backing data used by film resolvers.
pub struct FilmCastData {
    /// The IDs of the characters of the film.
    pub character_ids: Vec<String>,
}

/// Generate the mutually referencing types once so both tenants use identical Rust types.
#[allow(missing_docs)]
pub mod schema {
    cortenql::schema!(
        "../modules/filmography/schema/Character.graphqls",
        "../modules/filmography/schema/Film.graphqls",
        "schema/PageInfo.graphqls",
        "../modules/universe/schema/Planet.graphqls",
        "../modules/universe/schema/Species.graphqls",
        "../modules/universe/schema/Starship.graphqls",
        "../modules/universe/schema/Vehicle.graphqls",
    );
}
