use chrono::{DateTime, Utc};
use fenniku_models::{Credential, CredentialData, NewCredential};
use sqlx::types::Json;
use sqlx::{FromRow, PgConnection};
use ulid::Ulid;

use crate::DatabaseError;

#[derive(Debug, FromRow)]
struct CredentialRow {
    id: String,
    user_id: String,
    credential_type: String,
    data: Json<CredentialData>,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl TryFrom<CredentialRow> for Credential {
    type Error = DatabaseError;

    fn try_from(row: CredentialRow) -> Result<Self, Self::Error> {
        let data = row.data.0;
        let data_type = data.credential_type();

        if data_type.as_str() != row.credential_type {
            return Err(DatabaseError::InvalidCredential(format!(
                "stored credential type {} does not match data type {}",
                row.credential_type,
                data_type.as_str()
            )));
        }

        Ok(Self {
            id: Ulid::from_string(&row.id).expect("invalid ULID in credentials.id"),
            user_id: Ulid::from_string(&row.user_id).expect("invalid ULID in credentials.user_id"),
            data,
            created_at: row.created_at,
            updated_at: row.updated_at,
        })
    }
}

pub(crate) async fn create(
    conn: &mut PgConnection,
    credential: NewCredential,
) -> Result<Credential, DatabaseError> {
    let credential_type = credential.data.credential_type();

    let row = sqlx::query_as::<_, CredentialRow>(
        "INSERT INTO credentials (id, user_id, type, data)
         VALUES ($1, $2, $3, $4)
         RETURNING id, user_id, type AS credential_type, data, created_at, updated_at",
    )
    .bind(Ulid::generate().to_string())
    .bind(credential.user_id.to_string())
    .bind(credential_type.as_str())
    .bind(Json(credential.data))
    .fetch_one(conn)
    .await?;

    Credential::try_from(row)
}

pub(crate) async fn find_by_id(
    conn: &mut PgConnection,
    id: Ulid,
) -> Result<Option<Credential>, DatabaseError> {
    let row = sqlx::query_as::<_, CredentialRow>(
        "SELECT id, user_id, type AS credential_type, data, created_at, updated_at
         FROM credentials
         WHERE id = $1",
    )
    .bind(id.to_string())
    .fetch_optional(conn)
    .await?;

    row.map(Credential::try_from).transpose()
}

pub(crate) async fn find_by_user_id(
    conn: &mut PgConnection,
    user_id: Ulid,
) -> Result<Vec<Credential>, DatabaseError> {
    let rows = sqlx::query_as::<_, CredentialRow>(
        "SELECT id, user_id, type AS credential_type, data, created_at, updated_at
         FROM credentials
         WHERE user_id = $1
         ORDER BY created_at, id",
    )
    .bind(user_id.to_string())
    .fetch_all(conn)
    .await?;

    rows.into_iter().map(Credential::try_from).collect()
}

pub(crate) async fn update(
    conn: &mut PgConnection,
    id: Ulid,
    data: CredentialData,
) -> Result<Option<Credential>, DatabaseError> {
    let credential_type = data.credential_type();

    let row = sqlx::query_as::<_, CredentialRow>(
        "UPDATE credentials
         SET type = $2, data = $3, updated_at = NOW()
         WHERE id = $1
         RETURNING id, user_id, type AS credential_type, data, created_at, updated_at",
    )
    .bind(id.to_string())
    .bind(credential_type.as_str())
    .bind(Json(data))
    .fetch_optional(conn)
    .await?;

    row.map(Credential::try_from).transpose()
}

pub(crate) async fn delete(conn: &mut PgConnection, id: Ulid) -> Result<bool, DatabaseError> {
    let result = sqlx::query("DELETE FROM credentials WHERE id = $1")
        .bind(id.to_string())
        .execute(conn)
        .await?;

    Ok(result.rows_affected() > 0)
}
