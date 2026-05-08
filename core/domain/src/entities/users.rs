use crate::Result;
use chrono::{DateTime, Utc};

use crate::{
    errors::users::UserErrors,
    value_objects::{email::Email, user_roles::UserRole},
};

#[derive(Debug, Clone)]
pub struct User {
    pub id: uuid::Uuid,
    pub name: String,
    pub email: Email,
    pub verified: bool,
    pub password_hash: String,
    pub verification_token: Option<String>,
    pub token_expires_at: Option<DateTime<Utc>>,
    pub role: UserRole,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

const LEN_MAX_NAME_OF_USER: usize = 256;

impl User {
    pub fn new(
        id: uuid::Uuid,
        name: &str,
        email: &str,
        password_hash: &str,
        verification_token: Option<&str>,
        token_expires_at: Option<DateTime<Utc>>,
    ) -> Result<User> {
        if name.trim().is_empty() {
            return Err(UserErrors::NameOfUserEmpty.into());
        }
        if name.len() > LEN_MAX_NAME_OF_USER {
            return Err(UserErrors::NameOfUserTooLong(LEN_MAX_NAME_OF_USER).into());
        }
        let email = Email::new(email)?;

        let now = Utc::now();

        Ok(User {
            id,
            email,
            role: UserRole::User,
            verified: false,
            name: name.to_string(),
            password_hash: password_hash.to_string(),
            verification_token: verification_token.map(|t| t.to_string()),
            token_expires_at,
            created_at: now,
            updated_at: now,
        })
    }

    fn promote_user(&mut self) -> Result<()> {
        if self.role == UserRole::Admin {
            return Err(UserErrors::AlreadyAdmin.into());
        }

        self.role = UserRole::Admin;
        Ok(())
    }

    fn verify(&mut self) -> Result<()> {
        if self.verified {
            return Err(UserErrors::AlreadyVerified.into());
        }

        self.verified = true;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::errors::{DomainErrors, users::UserErrors};

    fn new_user() -> User {
        User::new(
            uuid::Uuid::now_v7(),
            "dinno",
            "dinno@gmail.com",
            "1234",
            Some("token"),
            Some(Utc::now()),
        )
        .unwrap()
    }

    #[test]
    fn create_new_user() {
        let token_expires_at = Utc::now();

        let before = Utc::now();
        let user = User::new(
            uuid::Uuid::now_v7(),
            "dinno",
            "dinno@gmail.com",
            "1234",
            Some("token"),
            Some(token_expires_at),
        )
        .unwrap();
        let after = Utc::now();

        assert!(!user.verified);
        assert!(!uuid::Uuid::is_nil(&user.id));
        assert_eq!(user.email.value(), "dinno@gmail.com");
        assert_eq!(user.token_expires_at, Some(token_expires_at));
        assert_eq!(user.name, "dinno");
        assert_eq!(user.verification_token, Some("token".to_string()));
        assert_eq!(user.password_hash, "1234");
        assert_eq!(user.role, UserRole::User);
        assert_eq!(user.created_at, user.updated_at);
        assert!(user.created_at >= before && user.created_at <= after);
        assert!(user.updated_at >= before && user.updated_at <= after);
    }

    #[test]
    fn promote_user() {
        let mut user = new_user();

        user.promote_user().unwrap();
        assert_eq!(user.role, UserRole::Admin);

        let res = user.promote_user();
        assert_eq!(res, Err(DomainErrors::User(UserErrors::AlreadyAdmin)));
    }

    #[test]
    fn verify_user() {
        let mut user = new_user();

        user.verify().unwrap();
        assert!(user.verified);

        let res = user.verify();
        assert_eq!(res, Err(DomainErrors::User(UserErrors::AlreadyVerified)));
    }
}
