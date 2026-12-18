use fenniku_models::{NewUser, User};
use sqlx::PgConnection;
use ulid::Ulid;

use crate::Database;
use crate::DatabaseError;
use crate::entities::user;
use crate::operations::OperationContext;

pub struct Users<'a> {
    context: OperationContext<'a>,
}

impl<'a> Users<'a> {
    pub(crate) fn database(database: &'a Database) -> Self {
        Self {
            context: OperationContext::Database(database),
        }
    }

    pub(crate) fn transaction(connection: &'a mut PgConnection) -> Self {
        Self {
            context: OperationContext::Transaction(connection),
        }
    }

    pub async fn create(&mut self, new_user: NewUser) -> Result<User, DatabaseError> {
        self.context
            .with_transaction(|connection| {
                Box::pin(async move { user::create(connection, new_user).await })
            })
            .await
    }

    pub async fn find_by_id(&mut self, id: Ulid) -> Result<Option<User>, DatabaseError> {
        self.context
            .with_connection(|connection| {
                Box::pin(async move { user::find_by_id(connection, id).await })
            })
            .await
    }

    pub async fn find_by_email(
        &mut self,
        email: impl AsRef<str>,
    ) -> Result<Option<User>, DatabaseError> {
        let email = email.as_ref().to_owned();

        self.context
            .with_connection(|connection| {
                Box::pin(async move { user::find_by_email(connection, email).await })
            })
            .await
    }

    pub async fn verify_email(&mut self, id: Ulid) -> Result<Option<User>, DatabaseError> {
        self.context
            .with_transaction(|connection| {
                Box::pin(async move { user::verify_email(connection, id).await })
            })
            .await
    }

    pub async fn delete(&mut self, id: Ulid) -> Result<bool, DatabaseError> {
        self.context
            .with_transaction(|connection| {
                Box::pin(async move { user::delete(connection, id).await })
            })
            .await
    }
}
