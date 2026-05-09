mod error;
mod response;
mod routes;
mod state;
mod users;

pub use routes::app_routes;
pub use state::*;

use crate::api::error::ApiError;
pub(crate) type Result<T> = std::result::Result<T, ApiError>;
