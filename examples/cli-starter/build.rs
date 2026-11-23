//! Generates the Rust types for the schema.
use std::error::Error;
use std::path::PathBuf;

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=schema.graphqls");
    let code = PathBuf::from(std::env::var("OUT_DIR")?).join("schema.rs");
    vd_tenant_codegen::generate_from_files(&["schema.graphqls"], &code).map_err(|error| error.to_string())?;
    Ok(())
}
