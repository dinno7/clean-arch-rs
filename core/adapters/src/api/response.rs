use axum::{
    Json,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use shared::api_response::{ApiResponse, Meta};

pub struct ApiSuccess<T: Serialize> {
    status: StatusCode,
    body: ApiResponse<T>,
}

impl<T: Serialize> ApiSuccess<T> {
    pub fn ok(data: T) -> Self {
        Self {
            status: StatusCode::OK,
            body: ApiResponse::success(data),
        }
    }

    pub fn created(data: T) -> Self {
        Self {
            status: StatusCode::CREATED,
            body: ApiResponse::success(data),
        }
    }

    pub fn ok_with_meta(data: T, meta: Meta) -> Self {
        Self {
            status: StatusCode::OK,
            body: ApiResponse::success_with_meta(data, meta),
        }
    }
}

pub struct ApiNoContent;

impl IntoResponse for ApiNoContent {
    fn into_response(self) -> Response {
        StatusCode::NO_CONTENT.into_response()
    }
}

impl<T: Serialize> IntoResponse for ApiSuccess<T> {
    fn into_response(self) -> Response {
        (self.status, Json(self.body)).into_response()
    }
}
