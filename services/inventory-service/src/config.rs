use serde::Deserialize;

#[derive(Debug, Deserialize, Clone)]
pub struct Config {
    #[serde(default = "default_host")]
    pub host: String,
    
    #[serde(default = "default_port")]
    pub port: u16,
    
    pub database_url: String,
    
    #[serde(default = "default_redis_url")]
    pub redis_url: String,
    
    #[serde(default = "default_redis_streams_url")]
    pub redis_streams_url: String,
    
    #[serde(default = "default_service_name")]
    pub service_name: String,
    
    #[serde(default = "default_service_version")]
    pub service_version: String,
    
    #[serde(default = "default_log_level")]
    pub log_level: String,
    
    #[serde(default = "default_dd_agent_host")]
    pub dd_agent_host: String,
    
    #[serde(default = "default_dd_service")]
    pub dd_service: String,
    
    #[serde(default = "default_dd_env")]
    pub dd_env: String,
    
    #[serde(default = "default_dd_version")]
    pub dd_version: String,
    
    #[serde(default = "default_low_stock_threshold")]
    pub low_stock_threshold: i32,
    
    #[serde(default = "default_reservation_ttl_seconds")]
    pub reservation_ttl_seconds: i64,
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    8004
}

fn default_redis_url() -> String {
    "redis://localhost:6379/0".to_string()
}

fn default_redis_streams_url() -> String {
    "redis://localhost:6379/0".to_string()
}

fn default_service_name() -> String {
    "inventory-service".to_string()
}

fn default_service_version() -> String {
    "1.0.0".to_string()
}

fn default_log_level() -> String {
    "info".to_string()
}

fn default_dd_agent_host() -> String {
    "localhost".to_string()
}

fn default_dd_service() -> String {
    "inventory-service".to_string()
}

fn default_dd_env() -> String {
    "development".to_string()
}

fn default_dd_version() -> String {
    "1.0.0".to_string()
}

fn default_low_stock_threshold() -> i32 {
    10
}

fn default_reservation_ttl_seconds() -> i64 {
    900 // 15 minutes
}

impl Config {
    pub fn from_env() -> Result<Self, envy::Error> {
        dotenv::dotenv().ok();
        envy::from_env::<Config>()
    }
}

