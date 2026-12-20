//! Any text is refused, or it is a schema that can be printed and read again.
#![no_main]
use libfuzzer_sys::fuzz_target;
use cortenql_graphql::graphql_schema::GraphQLSchema;

fuzz_target!(|text: &str| {
    if let Ok(schema) = GraphQLSchema::parse(text, "schema") {
        let sdl = schema.registry().to_sdl();
        let again = GraphQLSchema::parse(&sdl, "again").expect("it was just printed");
        assert_eq!(sdl, again.registry().to_sdl());
    }
});
