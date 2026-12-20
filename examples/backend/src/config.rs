//! The settings of the service, from environment variables.
use std::env::{self, VarError};
use std::error::Error;
use std::net::SocketAddr;

pub struct Config {
    /// `ADDRESS`. By default, only this computer can reach the service.
    pub address: SocketAddr,
    /// `DATABASE_URL`, such as `sqlite:blog.db`. By default, the data is gone when the service stops.
    pub database_url: String,
}
impl Config {
    /// Fails if a variable has an invalid value, so that a typing error does not go unnoticed.
    pub fn from_env() -> Result<Self, Box<dyn Error>> {
        let address = variable("ADDRESS", "127.0.0.1:8080")?;
        let address = address.parse().map_err(|error| format!("ADDRESS is '{address}': {error}"))?;
        Ok(Self { address, database_url: variable("DATABASE_URL", "sqlite::memory:")? })
    }
}

fn variable(name: &str, default: &str) -> Result<String, Box<dyn Error>> {
    match env::var(name) {
        Err(VarError::NotPresent) => Ok(default.to_owned()),
        value => value.map_err(|error| format!("{name}: {error}").into()),
    }
}
