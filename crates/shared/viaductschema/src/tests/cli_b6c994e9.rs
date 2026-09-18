// Draft only. Source core/shared/viaductschema/src/testFixtures/kotlin/viaduct/graphql/schema/cli/CLI.kt
use std::collections::{HashMap, HashSet};


// Kotlin line 6
pub fn main(args: Vec<String>) -> Inferred { CLI::new()::subcommands(Schema2CsvCommand::new())::main(args) }

// Kotlin line 22
pub struct CLI {

}

impl CLI {
    pub fn new() -> Self {
        Self {  }
    }
}
