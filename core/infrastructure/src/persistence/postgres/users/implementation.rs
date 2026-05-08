use application::{Result, ports::UserRepository};
use async_trait::async_trait;
use domain::entities::users::User;
use sqlx::{PgPool, query_as};

use crate::persistence::postgres::users::entity::UserEntity;

#[derive(Debug)]
pub struct UserRepoPG {
    db: PgPool,
}

impl UserRepoPG {
    pub fn new(db: PgPool) -> Self {
        Self { db }
    }
}

#[async_trait]
impl UserRepository for UserRepoPG {
    async fn save(&self, user: User) -> Result<User> {
        let u: UserEntity = user.into();
        let user_entity = sqlx::query_as!(
            UserEntity,
            r#"
            INSERT INTO 
            users(id,name,email,role,verified,password,verification_token,token_expires_at,created_at,updated_at)
            VALUES($1,$2,$3,$4,$5,$6,$7,$8,$9,$10)
            RETURNING *
            "#,
            u.id,
            u.name,
            u.email,
            u.role,
            u.verified,
            u.password,
            u.verification_token,
            u.token_expires_at,
            u.created_at,
            u.updated_at,
        ).fetch_one(&self.db).await.map_err(|e|application::AppError::Internal(e.into()))?;

        let user: User = user_entity.try_into()?;
        Ok(user)
    }

    async fn get_by_email(&self, email: &str) -> Result<Option<User>> {
        let user_entity = query_as!(
            UserEntity,
            r#"
            SELECT * FROM users WHERE email = $1;
            "#,
            email
        )
        .fetch_optional(&self.db)
        .await
        .map_err(|e| application::AppError::Internal(e.into()))?;

        match user_entity.map(User::try_from) {
            Some(Ok(u)) => Ok(Some(u)),
            Some(Err(e)) => Err(e),
            None => Ok(None),
        }
    }
}
