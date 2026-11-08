//! Generates the Rust types for the schema of each tutorial.
use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    for name in ["batching", "scopes", "users", "variables"] {
        let schema = format!("schemas/{name}.graphqls");
        println!("cargo::rerun-if-changed={schema}");
        let code = out.join(format!("{name}.rs"));
        vd_tenant_codegen::generate_from_files(&[schema], &code).map_err(|error| error.to_string())?;
    }
    Ok(())
}
