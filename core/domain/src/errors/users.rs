use thiserror::Error;

use crate::errors::email::EmailErrors;

#[derive(Debug, PartialEq, Eq, Error)]
pub enum UserErrors {
    #[error("Email not valid: {0}")]
    InvalidEmail(#[from] EmailErrors),

    #[error("Name of the user is not valid: {0}")]
    InvalidNameOfUser(String),
    #[error("Role {0} is not valid")]
    InvalidUserRole(String),
    #[error("User already is an Admin")]
    AlreadyAdmin,
    #[error("User already verified")]
    AlreadyVerified,
}
