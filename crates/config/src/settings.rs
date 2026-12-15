use serde::Deserialize;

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
    pub services: Services,
}
