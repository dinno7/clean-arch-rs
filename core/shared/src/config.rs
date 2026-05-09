use std::env;

use anyhow::anyhow;
use application::AppError;
use dotenvy::dotenv;

#[derive(Debug, Clone)]
pub struct Config {
    pub db_url: String,
    pub jwt_secret: String,
    pub jwt_max_age: i64,
    pub port: u16,
}

impl Config {
    pub fn new() -> Result<Config, AppError> {
        let _ = dotenv().expect("Failed to load .env file");

        let db_url = env::var("DATABASE_URL").map_err(|e| {
            AppError::Internal(anyhow!(format!("Failed to read DATABASE_URL: {e}")))
        })?;
        let jwt_secret: String = env::var("JWT_SECRET")
            .map_err(|e| AppError::Internal(anyhow!(format!("Failed to read JWT_SECRET: {e}"))))?;
        let jwt_max_age: i64 = env::var("JWT_MAX_AGE")
            .map_err(|e| AppError::Internal(anyhow!(format!("Failed to read JWT_MAX_AGE: {e}"))))?
            .parse()
            .expect("Can not parse JWT_MAX_AGE to i64");
        let port: u16 = env::var("PORT")
            .unwrap_or("3000".to_string())
            .parse()
            .expect("PORT is not valid, can not parse to u16");

        Ok(Config {
            db_url,
            jwt_secret,
            jwt_max_age,
            port,
        })
    }
}
