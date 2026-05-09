use std::sync::Arc;

use axum::{Router, routing::post};

use crate::api::{ApiState, users::handlers::register_user};

pub fn app_routes(state: Arc<ApiState>) -> Router {
    let users = Router::new().route("/register", post(register_user));

    Router::new()
        .nest("/api", Router::new().nest("/users", users))
        .with_state(state)
}
