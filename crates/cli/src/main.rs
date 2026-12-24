//! The command `cortenql`: creates services and adds modules to them.
mod files;
mod module;
mod name;
mod project;
mod schema;

use std::error::Error;
use std::io::Write;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::{Parser, Subcommand};

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Creates CortenQL services and adds modules to them.
#[derive(Parser)]
#[command(name = "cortenql", version)]
enum Command {
    /// Create a new service in a folder with its name
    New {
        /// The name of the service, such as my-app
        name: String,
        /// Use the crate `cortenql` in this folder and not the one on crates.io
        #[arg(long, value_name = "FOLDER")]
        cortenql_path: Option<PathBuf>,
    },
    /// Add something to the service in the current folder
    #[command(subcommand)]
    Add(Add),
}

#[derive(Subcommand)]
enum Add {
    /// Add a module: a crate with its own schema and resolvers
    Module {
        /// The name of the module, such as films
        name: String,
    },
}

fn run(command: Command) -> Result<String> {
    let folder = std::env::current_dir()?;
    match command {
        Command::New { name, cortenql_path } => project::create(&folder, &name, cortenql_path.as_deref()),
        Command::Add(Add::Module { name }) => module::add(&folder, &name),
    }
}

fn main() -> ExitCode {
    match run(Command::parse()) {
        Ok(message) => {
            // What was asked for is done, also if nobody can read this.
            let _ = writeln!(std::io::stdout(), "{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
