use std::sync::Arc;

use chrono::{Duration, Utc};
use domain::entities::users::User;
use rand::{RngExt, distr::Alphabetic};

use crate::{
    Result,
    dto::RegisterUserInput,
    ports::{Hasher, UserRepository},
};

#[derive(Clone)]
pub struct UserRegistrationUseCase {
    hasher: Arc<dyn Hasher>,
    user_repo: Arc<dyn UserRepository>,
}

impl UserRegistrationUseCase {
    pub fn new(hasher: Arc<dyn Hasher>, user_repo: Arc<dyn UserRepository>) -> Self {
        Self { hasher, user_repo }
    }
}

impl UserRegistrationUseCase {
    pub async fn execute(
        &self,
        RegisterUserInput {
            name,
            email,
            password,
        }: RegisterUserInput,
    ) -> Result<()> {
        // NOTE: Check for user existence
        let user = self.user_repo.get_by_email(&email).await?;
        if user.is_some() {
            return Err(crate::AppError::Conflict(format!(
                "User with {email} email already exists"
            )));
        }

        // NOTE: Hash password
        let pwd_hashed = self.hasher.hash(&password)?;

        // NOTE: Issue versification token + expire time
        let verification_token: String = rand::rng()
            .sample_iter(&Alphabetic)
            .take(32)
            .map(char::from)
            .collect();
        let token_expires_at = Utc::now() + Duration::hours(24);

        let user = User::new(
            uuid::Uuid::now_v7(),
            &name,
            &email,
            &pwd_hashed,
            Some(&verification_token),
            Some(token_expires_at),
        )?;

        // NOTE: Save user to DB
        let user = self.user_repo.save(user).await?;

        // TODO: Publish user.created event
        println!("💀 user > {:#?}", user);

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use domain::value_objects::{email::Email, user_roles::UserRole};
    use mockall::predicate::eq;

    use crate::{
        AppError,
        ports::{MockHasher, MockUserRepository},
    };

    use super::*;

    fn valid_input() -> RegisterUserInput {
        RegisterUserInput {
            name: "Dinno".to_string(),
            email: "dinno@gmail.com".to_string(),
            password: "secureP@ss1".to_string(),
        }
    }

    fn make_use_case(hasher: MockHasher, user_repo: MockUserRepository) -> UserRegistrationUseCase {
        UserRegistrationUseCase::new(Arc::new(hasher), Arc::new(user_repo))
    }

    #[tokio::test]
    async fn should_register_user_successfully_when_email_not_taken() {
        let mut hasher = MockHasher::new();
        hasher
            .expect_hash()
            .with(eq("secureP@ss1"))
            .times(1)
            .returning(|_| Ok("hashed_password".to_string()));

        let mut user_repo = MockUserRepository::new();
        user_repo
            .expect_get_by_email()
            .with(eq("dinno@gmail.com"))
            .times(1)
            .returning(|_| Ok(None));

        user_repo
            .expect_save()
            .times(1)
            .withf(|user: &User| {
                user.email.value() == "dinno@gmail.com"
                    && user.name == "Dinno"
                    && user.password_hash == "hashed_password"
                    && user.verification_token.is_some()
                    && user.token_expires_at.is_some()
            })
            .returning(Ok);

        let uc = make_use_case(hasher, user_repo);
        let result = uc.execute(valid_input()).await;

        assert!(result.is_ok());
    }

    #[tokio::test]
    async fn should_return_conflict_when_email_already_exists() {
        let mut hasher = MockHasher::new();
        hasher.expect_hash().never();

        let mut user_repo = MockUserRepository::new();
        user_repo
            .expect_get_by_email()
            .with(eq("dinno@gmail.com"))
            .times(1)
            .returning(|email| {
                Ok(Some(User {
                    email: Email::new(email).unwrap(),
                    id: uuid::Uuid::now_v7(),
                    name: String::default(),
                    verified: false,
                    password_hash: "password_hashed".to_string(),
                    verification_token: Some("token".to_string()),
                    token_expires_at: Some(Utc::now() + Duration::days(1)),
                    role: UserRole::User,
                    created_at: Utc::now(),
                    updated_at: Utc::now(),
                }))
            });

        user_repo.expect_save().never();

        let uc = make_use_case(hasher, user_repo);
        let result = uc.execute(valid_input()).await;

        assert!(matches!(result, Err(AppError::Conflict(msg)) if msg.contains("dinno@gmail.com")));
    }

    #[tokio::test]
    async fn should_propagate_error_when_get_by_email_fails() {
        let mut hasher = MockHasher::new();
        hasher.expect_hash().never();

        let mut user_repo = MockUserRepository::new();
        user_repo.expect_get_by_email().times(1).returning(|_| {
            Err(AppError::Internal(anyhow::format_err!(
                "DB connection lost"
            )))
        });

        user_repo.expect_save().never();

        let uc = make_use_case(hasher, user_repo);
        let result = uc.execute(valid_input()).await;

        assert!(matches!(result, Err(AppError::Internal(_))));
    }

    #[tokio::test]
    async fn should_propagate_error_when_save_fails() {
        let mut hasher = MockHasher::new();
        hasher.expect_hash().returning(|_| Ok("hashed".to_string()));

        let mut user_repo = MockUserRepository::new();
        user_repo.expect_get_by_email().returning(|_| Ok(None));

        user_repo
            .expect_save()
            .times(1)
            .returning(|_| Err(AppError::Internal(anyhow::format_err!("write failed"))));

        let uc = make_use_case(hasher, user_repo);
        let result = uc.execute(valid_input()).await;

        assert!(matches!(result, Err(AppError::Internal(_))));
    }

    #[tokio::test]
    async fn should_propagate_error_when_hasher_fails() {
        let mut hasher = MockHasher::new();
        hasher
            .expect_hash()
            .times(1)
            .returning(|_| Err(AppError::Internal(anyhow::format_err!("hashing failed"))));

        let mut user_repo = MockUserRepository::new();
        user_repo.expect_get_by_email().returning(|_| Ok(None));

        user_repo.expect_save().never();

        let uc = make_use_case(hasher, user_repo);
        let result = uc.execute(valid_input()).await;

        assert!(matches!(result, Err(AppError::Internal(_))));
    }

    #[tokio::test]
    async fn should_generate_verification_token_with_correct_length() {
        let mut hasher = MockHasher::new();
        hasher.expect_hash().returning(|_| Ok("hashed".to_string()));

        let mut user_repo = MockUserRepository::new();
        user_repo.expect_get_by_email().returning(|_| Ok(None));

        user_repo
            .expect_save()
            .times(1)
            .withf(|user: &User| {
                user.verification_token
                    .as_ref()
                    .is_some_and(|t| t.len() == 32)
            })
            .returning(Ok);

        let uc = make_use_case(hasher, user_repo);
        assert!(uc.execute(valid_input()).await.is_ok());
    }

    #[tokio::test]
    async fn should_set_token_expiry_approximately_24h_in_future() {
        let mut hasher = MockHasher::new();
        hasher.expect_hash().returning(|_| Ok("hashed".to_string()));

        let mut user_repo = MockUserRepository::new();
        user_repo.expect_get_by_email().returning(|_| Ok(None));

        let before = Utc::now() + Duration::hours(24) - Duration::seconds(5);
        let after = Utc::now() + Duration::hours(24) + Duration::seconds(5);

        user_repo
            .expect_save()
            .times(1)
            .withf(move |user: &User| {
                user.token_expires_at
                    .is_some_and(|t| t >= before && t <= after)
            })
            .returning(Ok);

        let uc = make_use_case(hasher, user_repo);
        assert!(uc.execute(valid_input()).await.is_ok());
    }
}
