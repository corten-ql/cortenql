//! The command `cortenql`: creates services.
mod files;
mod name;
mod project;

use std::error::Error;
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Parser;

type Result<T> = std::result::Result<T, Box<dyn Error>>;

/// Creates CortenQL services.
#[derive(Parser)]
#[command(name = "cortenql", version)]
enum Command {
    /// Create a new service in a folder with its name
    New {
        /// The name of the service, such as my-app
        name: String,
        /// Use the crate `cortenql` in this folder and not the one on GitHub
        #[arg(long, value_name = "FOLDER")]
        cortenql_path: Option<PathBuf>,
    },
}

fn run(command: Command) -> Result<String> {
    let folder = std::env::current_dir()?;
    match command {
        Command::New { name, cortenql_path } => project::create(&folder, &name, cortenql_path.as_deref()),
    }
}

fn main() -> ExitCode {
    match run(Command::parse()) {
        Ok(message) => {
            println!("{message}");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("error: {error}");
            ExitCode::FAILURE
        }
    }
}
