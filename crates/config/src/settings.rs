use serde::Deserialize;

#[derive(Debug, Clone, Deserialize)]
pub struct Database {
    pub url: String,
    #[serde(default = "default_max_connections")]
    pub max_connections: u32,
}

fn default_max_connections() -> u32 {
    10
}

#[derive(Debug, Clone, Deserialize)]
pub struct Juniper {
    pub address: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Services {
    pub juniper: Juniper,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Settings {
    pub database: Database,
    pub services: Services,
}
