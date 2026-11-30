use std::env;

#[derive(Debug, Clone)]
#[allow(unused)]
pub struct Config {
    pub app_bind:     String,
    pub database_url: String,
}

#[allow(unused)]
impl Config {
    pub fn from_dotenv() -> Result<Self, Box<dyn std::error::Error>> {
        dotenvy::dotenv().ok();

        let conf: Self = Self {
            app_bind: env::var("APP_BIND").unwrap_or("localhost:8000".to_string()),
            database_url:   env::var("DATABASE_URL")?,
        };

        Ok(conf)
    }
}