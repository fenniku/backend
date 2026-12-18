use fenniku_config::Database as DatabaseSettings;
use sqlx::postgres::{PgPool, PgPoolOptions};

use crate::DatabaseError;
use crate::operations::Operations;

mod transaction;

pub use transaction::DatabaseTransaction;

#[derive(Debug, Clone)]
pub struct Database {
    pool: PgPool,
}

impl Database {
    pub async fn connect(settings: &DatabaseSettings) -> Result<Self, DatabaseError> {
        let pool = PgPoolOptions::new()
            .max_connections(settings.max_connections)
            .connect(&settings.url)
            .await?;

        let database = Self { pool };
        database.migrate().await?;

        Ok(database)
    }

    async fn migrate(&self) -> Result<(), DatabaseError> {
        sqlx::migrate!("./migrations").run(&self.pool).await?;
        Ok(())
    }

    pub fn operations(&self) -> Operations<'_> {
        Operations::new(self)
    }

    pub async fn begin(&self) -> Result<DatabaseTransaction<'_>, DatabaseError> {
        Ok(DatabaseTransaction::new(self.pool.begin().await?))
    }

    pub(crate) fn pool(&self) -> &PgPool {
        &self.pool
    }
}
