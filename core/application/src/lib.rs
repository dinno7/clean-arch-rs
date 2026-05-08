pub mod dto;
mod errors;
pub mod ports;
pub mod usecases;

pub use errors::*;

pub type Result<T> = std::result::Result<T, AppError>;
