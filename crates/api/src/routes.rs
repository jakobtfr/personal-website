use std::sync::Arc;

use axum::{
    Json, Router,
    extract::{DefaultBodyLimit, State, rejection::JsonRejection},
    http::{HeaderValue, Method, StatusCode, header},
    routing::{get, post},
};
use serde::Serialize;
use tower_http::{
    cors::CorsLayer,
    trace::{DefaultMakeSpan, TraceLayer},
};

use crate::{
    contact::{ContactRequest, validate_contact},
    email::EmailProvider,
    error::AppError,
};

const MAX_BODY_BYTES: usize = 64 * 1024;

#[derive(Clone)]
struct AppState {
    email_provider: Arc<dyn EmailProvider>,
}

#[derive(Debug, Serialize)]
struct OkResponse {
    ok: bool,
}

pub fn router(
    email_provider: Arc<dyn EmailProvider>,
    allowed_origin: Option<HeaderValue>,
) -> Router {
    let state = AppState { email_provider };

    let app = Router::new()
        .route("/health", get(health))
        .route("/contact", post(contact))
        .layer(DefaultBodyLimit::max(MAX_BODY_BYTES))
        .layer(
            TraceLayer::new_for_http()
                .make_span_with(DefaultMakeSpan::new().include_headers(false)),
        )
        .with_state(state);

    if let Some(origin) = allowed_origin {
        app.layer(cors_layer(origin))
    } else {
        app
    }
}

async fn health() -> Json<OkResponse> {
    Json(OkResponse { ok: true })
}

async fn contact(
    State(state): State<AppState>,
    payload: Result<Json<ContactRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<OkResponse>), AppError> {
    let Json(payload) = payload.map_err(AppError::InvalidJson)?;
    let message = validate_contact(payload)?;
    state.email_provider.send_contact(message).await?;

    Ok((StatusCode::ACCEPTED, Json(OkResponse { ok: true })))
}

fn cors_layer(origin: HeaderValue) -> CorsLayer {
    CorsLayer::new()
        .allow_origin(origin)
        .allow_methods([Method::GET, Method::POST])
        .allow_headers([header::CONTENT_TYPE])
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use axum::{
        body::{Body, to_bytes},
        http::{Request, StatusCode, header},
    };
    use serde_json::{Value, json};
    use tower::ServiceExt;

    use crate::email::StubEmailProvider;

    use super::router;

    #[tokio::test]
    async fn health_returns_ok() {
        let app = router(Arc::new(StubEmailProvider), None);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/health")
                    .body(Body::empty())
                    .expect("request should build"),
            )
            .await
            .expect("request should complete");

        assert_eq!(response.status(), StatusCode::OK);

        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body should read");
        let value: Value = serde_json::from_slice(&body).expect("body should be JSON");

        assert_eq!(value, json!({ "ok": true }));
    }

    #[tokio::test]
    async fn invalid_contact_returns_validation_errors() {
        let app = router(Arc::new(StubEmailProvider), None);

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/contact")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(
                        r#"{"name":" ","email":"not-email","message":" "}"#,
                    ))
                    .expect("request should build"),
            )
            .await
            .expect("request should complete");

        assert_eq!(response.status(), StatusCode::BAD_REQUEST);

        let body = to_bytes(response.into_body(), usize::MAX)
            .await
            .expect("body should read");
        let value: Value = serde_json::from_slice(&body).expect("body should be JSON");

        assert_eq!(value["ok"], false);
        assert!(value["errors"]["name"].is_array());
        assert!(value["errors"]["email"].is_array());
        assert!(value["errors"]["message"].is_array());
    }

    #[tokio::test]
    async fn contact_accepts_5000_character_multibyte_message() {
        let app = router(Arc::new(StubEmailProvider), None);
        let body = format!(
            r#"{{"name":"Ada","email":"ada@example.com","message":"{}"}}"#,
            "🙂".repeat(5_000)
        );

        let response = app
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/contact")
                    .header(header::CONTENT_TYPE, "application/json")
                    .body(Body::from(body))
                    .expect("request should build"),
            )
            .await
            .expect("request should complete");

        assert_eq!(response.status(), StatusCode::ACCEPTED);
    }
}
