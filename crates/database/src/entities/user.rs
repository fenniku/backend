use chrono::{DateTime, Utc};
use fenniku_models::{NewUser, User};
use sqlx::{FromRow, PgConnection};
use ulid::Ulid;

use crate::DatabaseError;

#[derive(Debug, FromRow)]
pub(crate) struct UserRow {
    id: String,
    name: String,
    email: String,
    email_verified: bool,
    created_at: DateTime<Utc>,
    updated_at: DateTime<Utc>,
}

impl From<UserRow> for User {
    fn from(row: UserRow) -> Self {
        Self {
            id: Ulid::from_string(&row.id).expect("invalid ULID in users.id"),
            name: row.name,
            email: row.email,
            email_verified: row.email_verified,
            created_at: row.created_at,
            updated_at: row.updated_at,
        }
    }
}

pub(crate) async fn create(conn: &mut PgConnection, user: NewUser) -> Result<User, DatabaseError> {
    let row = sqlx::query_as::<_, UserRow>(
        "INSERT INTO users (id, name, email)
         VALUES ($1, $2, $3)
         RETURNING id, name, email, email_verified, created_at, updated_at",
    )
    .bind(Ulid::generate().to_string())
    .bind(user.name)
    .bind(user.email)
    .fetch_one(conn)
    .await?;

    Ok(row.into())
}

pub(crate) async fn find_by_id(
    conn: &mut PgConnection,
    id: Ulid,
) -> Result<Option<User>, DatabaseError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, name, email, email_verified, created_at, updated_at
         FROM users
         WHERE id = $1",
    )
    .bind(id.to_string())
    .fetch_optional(conn)
    .await?;

    Ok(row.map(Into::into))
}

pub(crate) async fn find_by_email(
    conn: &mut PgConnection,
    email: impl AsRef<str>,
) -> Result<Option<User>, DatabaseError> {
    let row = sqlx::query_as::<_, UserRow>(
        "SELECT id, name, email, email_verified, created_at, updated_at
         FROM users
         WHERE email = $1",
    )
    .bind(email.as_ref())
    .fetch_optional(conn)
    .await?;

    Ok(row.map(Into::into))
}

pub(crate) async fn verify_email(
    conn: &mut PgConnection,
    id: Ulid,
) -> Result<Option<User>, DatabaseError> {
    let row = sqlx::query_as::<_, UserRow>(
        "UPDATE users
         SET email_verified = TRUE, updated_at = NOW()
         WHERE id = $1
         RETURNING id, name, email, email_verified, created_at, updated_at",
    )
    .bind(id.to_string())
    .fetch_optional(conn)
    .await?;

    Ok(row.map(Into::into))
}

pub(crate) async fn delete(conn: &mut PgConnection, id: Ulid) -> Result<bool, DatabaseError> {
    let result = sqlx::query("DELETE FROM users WHERE id = $1")
        .bind(id.to_string())
        .execute(conn)
        .await?;

    Ok(result.rows_affected() > 0)
}
