use application::{AppError, Result, hasher::Hasher};
use argon2::{
    Argon2, PasswordHash, PasswordHasher, PasswordVerifier,
    password_hash::{Error, SaltString, rand_core::OsRng},
};
use async_trait::async_trait;
use thiserror::Error;

#[derive(Debug)]
pub struct Argon2Hasher {}

impl Argon2Hasher {
    pub fn new() -> Self {
        return Self {};
    }
}

#[derive(Debug, Error)]
enum HasherError {
    #[error("")]
    FailedToHash(Error),

    #[error("")]
    FailedToVerified(Error),
}

impl Hasher for Argon2Hasher {
    fn hash(&self, input: &str) -> Result<String> {
        let salt = SaltString::generate(&mut OsRng);
        let hashed = Argon2::default()
            .hash_password(input.as_bytes(), &salt)
            .map_err(|e| AppError::Internal(HasherError::FailedToHash(e).into()))?
            .to_string();

        Ok(hashed)
    }

    fn compare(&self, input: &str, hashed: &str) -> Result<bool> {
        let parsed_hash = PasswordHash::new(hashed)
            .map_err(|e| AppError::Internal(HasherError::FailedToVerified(e).into()))?;
        let is_same = Argon2::default()
            .verify_password(input.as_bytes(), &parsed_hash)
            .is_ok();

        Ok(is_same)
    }
}
