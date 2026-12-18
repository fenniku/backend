mod credentials;
mod users;

use std::future::Future;
use std::pin::Pin;

use sqlx::PgConnection;

use crate::Database;
use crate::DatabaseError;

pub use credentials::Credentials;
pub use users::Users;

pub(crate) enum OperationContext<'a> {
    Database(&'a Database),
    Transaction(&'a mut PgConnection),
}

type OperationFuture<'a, T> = Pin<Box<dyn Future<Output = Result<T, DatabaseError>> + 'a>>;

impl OperationContext<'_> {
    /// Runs an operation against a pooled connection or the caller's existing transaction connection.
    pub(crate) async fn with_connection<T>(
        &mut self,
        operation: impl for<'connection> FnOnce(
            &'connection mut PgConnection,
        ) -> OperationFuture<'connection, T>,
    ) -> Result<T, DatabaseError> {
        match self {
            Self::Database(database) => {
                let mut connection = database.pool().acquire().await?;
                operation(&mut connection).await
            }
            Self::Transaction(connection) => operation(&mut **connection).await,
        }
    }

    /// Runs a write in an automatically managed transaction or in the caller's existing transaction.
    pub(crate) async fn with_transaction<T>(
        &mut self,
        operation: impl for<'connection> FnOnce(
            &'connection mut PgConnection,
        ) -> OperationFuture<'connection, T>,
    ) -> Result<T, DatabaseError> {
        match self {
            Self::Database(database) => {
                let mut transaction = database.begin().await?;
                let result = operation(transaction.connection()).await?;
                transaction.commit().await?;
                Ok(result)
            }
            Self::Transaction(connection) => operation(&mut **connection).await,
        }
    }
}

pub struct Operations<'a> {
    database: &'a Database,
}

impl<'a> Operations<'a> {
    pub(crate) fn new(database: &'a Database) -> Self {
        Self { database }
    }

    pub fn users(&self) -> Users<'a> {
        Users::database(self.database)
    }

    pub fn credentials(&self) -> Credentials<'a> {
        Credentials::database(self.database)
    }
}

pub struct TransactionOperations<'a> {
    connection: &'a mut PgConnection,
}

impl<'a> TransactionOperations<'a> {
    pub(crate) fn new(connection: &'a mut PgConnection) -> Self {
        Self { connection }
    }

    pub fn users(&mut self) -> Users<'_> {
        Users::transaction(&mut *self.connection)
    }

    pub fn credentials(&mut self) -> Credentials<'_> {
        Credentials::transaction(&mut *self.connection)
    }
}
