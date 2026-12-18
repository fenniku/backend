use sqlx::{PgConnection, Postgres, Transaction};

use crate::DatabaseError;
use crate::operations::TransactionOperations;

pub struct DatabaseTransaction<'a> {
    transaction: Transaction<'a, Postgres>,
}

impl<'a> DatabaseTransaction<'a> {
    pub(crate) fn new(transaction: Transaction<'a, Postgres>) -> Self {
        Self { transaction }
    }

    pub fn operations(&mut self) -> TransactionOperations<'_> {
        TransactionOperations::new(self.connection())
    }

    pub async fn commit(self) -> Result<(), DatabaseError> {
        self.transaction.commit().await?;
        Ok(())
    }

    pub async fn rollback(self) -> Result<(), DatabaseError> {
        self.transaction.rollback().await?;
        Ok(())
    }

    pub(crate) fn connection(&mut self) -> &mut PgConnection {
        &mut self.transaction
    }
}
