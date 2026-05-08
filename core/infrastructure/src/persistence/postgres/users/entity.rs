use std::str::FromStr;

use application::AppError;
use domain::{
    entities::users::User,
    value_objects::{email::Email, user_roles::UserRole},
};
use sqlx::{
    prelude::FromRow,
    types::{
        chrono::{DateTime, Utc},
        uuid,
    },
};

#[derive(Debug, Clone, FromRow)]
pub(crate) struct UserEntity {
    pub id: uuid::Uuid,
    pub name: String,
    pub email: String,
    pub verified: bool,
    pub password: Vec<u8>,
    pub verification_token: Option<String>,
    pub token_expires_at: Option<DateTime<Utc>>,
    pub role: String,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

impl From<User> for UserEntity {
    fn from(
        User {
            id,
            name,
            email,
            role,
            password_hash,
            verified,
            token_expires_at,
            verification_token,
            created_at,
            updated_at,
        }: User,
    ) -> Self {
        UserEntity {
            id,
            name,
            email: email.value().to_string(),
            verified,
            password: password_hash.into(),
            verification_token,
            token_expires_at,
            role: role.to_string(),
            created_at,
            updated_at,
        }
    }
}

impl TryFrom<UserEntity> for User {
    type Error = AppError;
    fn try_from(value: UserEntity) -> std::result::Result<Self, Self::Error> {
        let email = Email::new(&value.email)?;
        let password_hash =
            String::from_utf8(value.password).map_err(|e| AppError::Internal(e.into()))?;
        let role = UserRole::from_str(&value.role).map_err(|e| AppError::Internal(e.into()))?;
        Ok(User {
            id: value.id,
            name: value.name,
            email,
            role,
            password_hash,
            verified: value.verified,
            verification_token: value.verification_token,
            token_expires_at: value.token_expires_at,
            created_at: value.created_at,
            updated_at: value.updated_at,
        })
    }
}
