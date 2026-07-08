use std::collections::BTreeMap;

use axum::{
    Json,
    extract::rejection::JsonRejection,
    http::StatusCode,
    response::{IntoResponse, Response},
};
use serde::Serialize;
use tracing::error;

use crate::{contact::ContactValidationError, email::EmailError};

#[derive(Debug)]
pub enum AppError {
    InvalidJson(JsonRejection),
    Validation(ContactValidationError),
    Email(EmailError),
}

#[derive(Debug, Serialize)]
struct ErrorResponse<T> {
    ok: bool,
    errors: T,
}

impl From<ContactValidationError> for AppError {
    fn from(error: ContactValidationError) -> Self {
        Self::Validation(error)
    }
}

impl From<EmailError> for AppError {
    fn from(error: EmailError) -> Self {
        Self::Email(error)
    }
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        match self {
            Self::InvalidJson(rejection) => {
                let status = if rejection.status() == StatusCode::PAYLOAD_TOO_LARGE {
                    StatusCode::PAYLOAD_TOO_LARGE
                } else {
                    StatusCode::BAD_REQUEST
                };
                let mut errors = BTreeMap::new();
                errors.insert(
                    "body",
                    vec!["must be valid JSON matching the contact schema"],
                );
                error!(error = %rejection, "invalid JSON request body");
                (status, Json(ErrorResponse { ok: false, errors })).into_response()
            }
            Self::Validation(error) => (
                StatusCode::BAD_REQUEST,
                Json(ErrorResponse {
                    ok: false,
                    errors: error.errors,
                }),
            )
                .into_response(),
            Self::Email(error) => {
                let mut errors = BTreeMap::new();
                errors.insert("contact", vec!["message could not be sent"]);
                error!(error = %error, "contact email send failed");
                (
                    StatusCode::BAD_GATEWAY,
                    Json(ErrorResponse { ok: false, errors }),
                )
                    .into_response()
            }
        }
    }
}
