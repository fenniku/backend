use std::sync::LazyLock;

use config::{Config, Environment, File, FileFormat};

pub use config::ConfigError;

mod settings;

pub use settings::{Database, Juniper, Services, Settings};

const BASE_CONFIG_FILE: &str = "fenniku.toml";
const ENVIRONMENT_VARIABLE: &str = "FENNIKU_ENVIRONMENT";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Profile {
    Development,
    Production,
}

impl Profile {
    pub fn detect() -> Self {
        match std::env::var(ENVIRONMENT_VARIABLE).ok().as_deref() {
            Some("production" | "prod") => Self::Production,
            Some("development" | "dev") => Self::Development,
            _ if cfg!(debug_assertions) => Self::Development,
            _ => Self::Production,
        }
    }

    fn overlay_file(self) -> &'static str {
        match self {
            Self::Development => "fenniku.development.toml",
            Self::Production => "fenniku.production.toml",
        }
    }
}

impl Settings {
    pub fn load() -> Result<Self, ConfigError> {
        let profile = Profile::detect();

        Config::builder()
            .add_source(File::new(BASE_CONFIG_FILE, FileFormat::Toml).required(true))
            .add_source(File::new(profile.overlay_file(), FileFormat::Toml).required(false))
            .add_source(Environment::with_prefix("FENNIKU").separator("_"))
            .build()?
            .try_deserialize()
    }
}

pub fn load() -> Result<Settings, ConfigError> {
    Settings::load()
}

pub fn settings() -> &'static Settings {
    static SETTINGS: LazyLock<Settings> = LazyLock::new(|| {
        Settings::load().unwrap_or_else(|err| panic!("failed to load configuration: {err}"))
    });

    &SETTINGS
}
