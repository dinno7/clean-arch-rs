use std::sync::Arc;

use chrono::{Duration, Utc};
use domain::entities::users::User;
use rand::{RngExt, distr::Alphabetic};

use crate::{
    Result,
    dto::RegisterUserInput,
    ports::{Hasher, UserRepository},
};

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
