
use axum::Json;
use axum::extract::{Path, State};
use axum::http::{HeaderMap, StatusCode};

use crate::{
    api::routes::AppState,
    database::secrets::insert_replicated_secret,
    models::secret::{
        CreateSecretRequest,
        CreateSecretResponse,
        GetSecretResponse,
        Secret,
    },
    services::secrets::{create_secret, retrieve_secret},
};

pub async fn post_secret(
    State(state): State<AppState>,
    payload: Json<CreateSecretRequest>,
) -> Result<Json<CreateSecretResponse>, (StatusCode, String)> {
    let response = create_secret(
        &state.pool,
        &state.vault,
        payload,
    )
    .await
    .map_err(|e| {
        eprintln!("Failed to create secret: {e:#}");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to create secret".to_string(),
        )
    })?;

    Ok(Json(response))
}

pub async fn get_secret(
    State(state): State<AppState>,
    Path(name): Path<String>,
) -> Result<Json<GetSecretResponse>, (StatusCode, String)> {
    let secret = retrieve_secret(
        &state.pool,
        &state.vault,
        name,
    )
    .await
    .map_err(|e| {
        eprintln!("Failed to retrieve secret: {e:#}");
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "Failed to retrieve secret".to_string(),
        )
    })?;

    Ok(Json(secret))
}

// Receives an already encrypted secret from another node.

pub async fn replicate_secret(
    State(state): State<AppState>,
    request: axum::extract::Request,
) -> Result<StatusCode, (StatusCode, String)> {

    let expected_token = std::env::var("REPLICATION_TOKEN")
        .expect("REPLICATION_TOKEN must be set");

    let provided_token = request
        .headers()
        .get("x-replication-token")
        .and_then(|value| value.to_str().ok());

    if provided_token != Some(expected_token.as_str()) {
        eprintln!("Rejected replication request: invalid token");

        return Err((
            StatusCode::UNAUTHORIZED,
            "Invalid replication token".to_string(),
        ));
    }

    let body = axum::body::to_bytes(request.into_body(), 1024 * 1024)
        .await
        .map_err(|e| {
            (
                StatusCode::BAD_REQUEST,
                format!("Failed to read request body: {e}"),
            )
        })?;

    let secret: Secret = serde_json::from_slice(&body)
        .map_err(|e| {
            (
                StatusCode::UNPROCESSABLE_ENTITY,
                format!("Invalid secret JSON: {e}"),
            )
        })?;

    insert_replicated_secret(&state.pool, &secret)
        .await
        .map_err(|e| {
            eprintln!("Failed to insert replicated secret: {e:#}");
            (
                StatusCode::INTERNAL_SERVER_ERROR,
                "Failed to replicate secret".to_string(),
            )
        })?;

    Ok(StatusCode::CREATED)
}
