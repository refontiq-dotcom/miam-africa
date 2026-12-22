use std::{env, net::IpAddr, str::FromStr};

#[derive(Clone, Debug)]
pub struct Settings {
    pub host: IpAddr,
    pub port: u16,
    pub database_url: Option<String>,
    pub database_max_connections: u32,
}

impl Settings {
    pub fn from_env() -> Result<Self, String> {
        let host = env::var("API_HOST")
            .unwrap_or_else(|_| "0.0.0.0".to_owned());
        let host = IpAddr::from_str(&host).map_err(|error| format!("Invalid API_HOST: {error}"))?;

        let port = env::var("API_PORT")
            .unwrap_or_else(|_| "8080".to_owned())
            .parse::<u16>()
            .map_err(|error| format!("Invalid API_PORT: {error}"))?;

        let database_max_connections = env::var("DATABASE_MAX_CONNECTIONS")
            .unwrap_or_else(|_| "10".to_owned())
            .parse::<u32>()
            .map_err(|error| format!("Invalid DATABASE_MAX_CONNECTIONS: {error}"))?;

        if database_max_connections == 0 {
            return Err("DATABASE_MAX_CONNECTIONS must be greater than zero".to_owned());
        }

        let database_url = env::var("DATABASE_URL").ok().filter(|value| !value.trim().is_empty());

        Ok(Self { host, port, database_url, database_max_connections })
    }
}
