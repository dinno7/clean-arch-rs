use thiserror::Error;

use crate::errors::{email::EmailErrors, users::UserErrors};

pub mod email;
pub mod users;

#[derive(Debug, PartialEq, Eq, Error)]
pub enum DomainErrors {
    #[error(transparent)]
    User(#[from] UserErrors),

    #[error(transparent)]
    Email(#[from] EmailErrors),
}
