use std::sync::Arc;

use application::dto::RegisterUserInput;
use axum::{Json, extract::State};
use serde::Deserialize;

use crate::{
    Result,
    api::{ApiState, response::ApiNoContent},
};

#[derive(Debug, Deserialize)]
pub struct RegistrationRequest {
    name: String,
    email: String,
    password: String,
}

pub(crate) async fn register_user(
    State(s): State<Arc<ApiState>>,
    Json(RegistrationRequest {
        name,
        email,
        password,
    }): Json<RegistrationRequest>,
) -> Result<ApiNoContent> {
    s.services
        .users
        .register(RegisterUserInput {
            name: name.clone(),
            email: email.clone(),
            password,
        })
        .await?;

    Ok(ApiNoContent)
}
