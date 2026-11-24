//! Generates the Rust types for the schema.
use std::error::Error;
use std::path::PathBuf;

const FILES: [&str; 7] = ["Character", "Film", "PageInfo", "Planet", "Species", "Starship", "Vehicle"];

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo::rerun-if-changed=schema");
    let files = FILES.map(|name| format!("schema/{name}.graphqls"));
    let code = PathBuf::from(std::env::var("OUT_DIR")?).join("schema.rs");
    vd_tenant_codegen::generate_from_files(&files, &code).map_err(|error| error.to_string())?;
    Ok(())
}
