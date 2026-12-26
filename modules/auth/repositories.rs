use sqlx::PgPool;

use crate::{error::AppError, modules::auth::types::LoginCheck};

#[derive(Clone)]
pub struct AuthRepository {
    db: PgPool,
}

impl AuthRepository {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }

    pub async fn check_username(&self, username: &str) -> Result<Option<LoginCheck>, AppError> {
        let row = sqlx::query_as::<_, LoginCheck>(
            "SELECT username, password FROM users WHERE username = $1",
        )
        .bind(&username)
        .fetch_optional(&self.db)
        .await?;

        Ok(row)
    }
}
