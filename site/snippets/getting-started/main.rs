//! The app of `docs/getting-started.md`. `tests/documents.rs` compares the code.
mod greetings;

use cortenql::prelude::*;

#[tokio::main]
async fn main() -> Result<()> {
    let cortenql: CortenQL = compose([greetings::module()?])?.build().await?;
    let result = cortenql.execute(ExecutionInput::new("{ greeting }"), &SchemaId::Base).await?;
    println!("{:?}", result.to_specification());
    Ok(())
}
