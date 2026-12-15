use fenniku_models::{Example, NewExample};
use uuid::Uuid;

use crate::models::example::model::ExampleRow;
use crate::{Database, DatabaseError};

impl Database {
    pub async fn create_example(&self, example: NewExample) -> Result<Example, DatabaseError> {
        let row = sqlx::query_as::<_, ExampleRow>(
            "INSERT INTO examples (id, name)
             VALUES ($1, $2)
             RETURNING id, name, created_at, updated_at",
        )
        .bind(Uuid::new_v4())
        .bind(example.name)
        .fetch_one(self.pool())
        .await?;

        Ok(row.into())
    }
}
