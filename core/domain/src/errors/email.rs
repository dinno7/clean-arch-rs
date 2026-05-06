use thiserror::Error;

#[derive(Debug, PartialEq, Eq, Error)]
pub enum EmailErrors {
    #[error("Email can not be empty")]
    Empty,
    #[error("Email {0} is not vaild")]
    Invalid(String),
}
