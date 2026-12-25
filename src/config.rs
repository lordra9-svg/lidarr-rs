use std::env;

use anyhow::{Context, Result};

#[derive(Clone, Debug)]
pub struct Config {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub api_key: Option<String>,
    pub secure_cookies: bool,
}

impl Config {
    pub fn from_env() -> Result<Self> {
        let host = env::var("LIDARR_RS_HOST").unwrap_or_else(|_| "0.0.0.0".to_string());
        let port = env::var("LIDARR_RS_PORT")
            .ok()
            .map(|value| {
                value
                    .parse::<u16>()
                    .context("LIDARR_RS_PORT must be a number")
            })
            .transpose()?
            .unwrap_or(8686);
        let database_url = env::var("LIDARR_RS_DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/lidarr-rs.db?mode=rwc".to_string());
        let api_key = env::var("LIDARR_RS_API_KEY").ok();
        let secure_cookies = env::var("LIDARR_RS_SECURE_COOKIES")
            .map(|value| matches!(value.to_ascii_lowercase().as_str(), "1" | "true" | "yes"))
            .unwrap_or(false);

        Ok(Self {
            host,
            port,
            database_url,
            api_key,
            secure_cookies,
        })
    }
}
