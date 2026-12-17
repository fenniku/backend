use fenniku_config::Settings;
use fenniku_database::Database;

#[derive(Debug, Clone)]
pub struct AppState {
    pub settings: Settings,
    pub database: Database,
}

impl AppState {
    pub fn new(settings: Settings, database: Database) -> Self {
        Self { settings, database }
    }
}
