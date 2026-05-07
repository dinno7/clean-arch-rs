use crate::errors::DomainErrors;

pub mod entities;
pub mod errors;
pub mod value_objects;

pub(crate) type Result<T> = std::result::Result<T, DomainErrors>;
