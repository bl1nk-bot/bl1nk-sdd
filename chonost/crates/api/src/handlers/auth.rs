//! Auth handlers for OAuth2 flows (Shelved / Placeholder)

use ax_auth::headers::HeaderMap;
use axum::{
    extract::{Query, State},
    http::{header, StatusCode},
    response::{IntoResponse, Redirect, Response},
    Json,
};
use crate::state::AppState;
use serde::Deserialize;
use serde_json::json;

#[derive(Deserialize)]
pub struct LoginParams {
    pub provider: String,
}

#[derive(Deserialize)]
pub struct CallbackParams {
    pub code: String,
    pub state: String,
}

/// Initiate Login: Redirects user to the external Auth Provider
pub async fn login(
    Query(params): Query<LoginParams>,
) -> impl IntoResponse {
    // In a real scenario, this would build the URL based on CLIENT_ID and REDIRECT_URI
    let auth_url = match params.provider.as_str() {
        "google" => "https://accounts.google.com/o/oauth2/v2/auth?...",
        "github" => "https://github.com/login/oauth/authorize?...",
        _ => return (StatusCode::BAD_REQUEST, "Unknown provider").into_response(),
    };

    Redirect::temporary(auth_url).into_response()
}

/// Handle Callback: Received after user authenticates with the provider
pub async fn callback(
    State(state): State<crate::state::AppState>,
    Query(params): Query<CallbackParams>,
) -> impl IntoResponse {
    // 1. Exchange code for token (Shelved)
    // 2. Fetch user info from provider (Shelved)
    // 3. Upsert user into TiDB (Shelved)
    
    info!("Received auth callback with code: {}", params.code);

    Json(json!({
        "status": "success",
        "message": "Authenticated successfully (Mock)",
        "token": "mock_jwt_token_here",
        "user": {
            "id": 1,
            "email": "user@example.com"
        }
    })).into_response()
}
