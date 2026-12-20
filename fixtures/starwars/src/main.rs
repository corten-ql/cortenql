use cortenql::prelude::*;

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<()> {
    let service = compose([characters::module()?, planets::module()?])?.build().await?;
    let response = service.execute(ExecutionInput::new("{ hero planet }"), &SchemaId::Base).await?;
    println!("{}", response.to_specification()["data"]);
    Ok(())
}

#[cfg(test)]
mod tests;
