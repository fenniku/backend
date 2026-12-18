use fenniku_models::{Credential, CredentialData, NewCredential};
use sqlx::PgConnection;
use ulid::Ulid;

use crate::Database;
use crate::DatabaseError;
use crate::entities::credential;
use crate::operations::OperationContext;

pub struct Credentials<'a> {
    context: OperationContext<'a>,
}

impl<'a> Credentials<'a> {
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

    pub async fn create(
        &mut self,
        new_credential: NewCredential,
    ) -> Result<Credential, DatabaseError> {
        self.context
            .with_transaction(|connection| {
                Box::pin(async move { credential::create(connection, new_credential).await })
            })
            .await
    }

    pub async fn find_by_id(&mut self, id: Ulid) -> Result<Option<Credential>, DatabaseError> {
        self.context
            .with_connection(|connection| {
                Box::pin(async move { credential::find_by_id(connection, id).await })
            })
            .await
    }

    pub async fn find_by_user_id(
        &mut self,
        user_id: Ulid,
    ) -> Result<Vec<Credential>, DatabaseError> {
        self.context
            .with_connection(|connection| {
                Box::pin(async move { credential::find_by_user_id(connection, user_id).await })
            })
            .await
    }

    pub async fn update(
        &mut self,
        id: Ulid,
        data: CredentialData,
    ) -> Result<Option<Credential>, DatabaseError> {
        self.context
            .with_transaction(|connection| {
                Box::pin(async move { credential::update(connection, id, data).await })
            })
            .await
    }

    pub async fn delete(&mut self, id: Ulid) -> Result<bool, DatabaseError> {
        self.context
            .with_transaction(|connection| {
                Box::pin(async move { credential::delete(connection, id).await })
            })
            .await
    }
}
