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
        "../filmography/schema/Character.graphqls",
        "../filmography/schema/Film.graphqls",
        "schema/PageInfo.graphqls",
        "../universe/schema/Planet.graphqls",
        "../universe/schema/Species.graphqls",
        "../universe/schema/Starship.graphqls",
        "../universe/schema/Vehicle.graphqls",
    );
}
