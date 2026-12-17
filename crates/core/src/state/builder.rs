use crate::error::AppError;
use crate::state::AppState;

#[derive(Debug, Default)]
pub struct AppStateBuilder;

impl AppStateBuilder {
    pub fn new() -> Self {
        Self
    }

    pub async fn build(self) -> Result<AppState, AppError> {
        let settings = fenniku_config::load()?;
        let database = fenniku_database::Database::connect(&settings.database).await?;

        Ok(AppState::new(settings, database))
    }
}
