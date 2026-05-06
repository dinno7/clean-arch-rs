use std::{fmt::Display, str::FromStr};

use crate::errors::users::UserErrors;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum UserRole {
    User,
    Admin,
}

impl Display for UserRole {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let role_str = match self {
            Self::User => "user",
            Self::Admin => "admin",
        };
        write!(f, "{}", role_str)
    }
}

impl FromStr for UserRole {
    type Err = UserErrors;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.to_lowercase().trim() {
            "user" => Ok(UserRole::User),
            "admin" => Ok(UserRole::Admin),
            _ => Err(UserErrors::InvalidUserRole(s.to_string())),
        }
    }
}
