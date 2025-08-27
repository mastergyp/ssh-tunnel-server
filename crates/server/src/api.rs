use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::Json,
    routing::{get, post},
    Router,
};
use serde_json::Value;
use std::{collections::HashMap, sync::Arc};
use tower_http::cors::CorsLayer;
use tracing::{debug, error, info};
use tunnel_common::{
    config::ServerConfig,
    dto::*,
    types::TunnelInfo,
};
use uuid::Uuid;

use crate::tunnel_manager::TunnelManager;

pub struct AppState {
    pub config: ServerConfig,
    pub tunnel_manager: TunnelManager,
}

pub fn create_router(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/api/v1/register", post(register))
        .route("/api/v1/confirm-key", post(confirm_key))
        .route("/api/v1/heartbeat", post(heartbeat))
        .route("/api/v1/revoke", post(revoke))
        .route("/api/v1/status", get(status))
        .layer(CorsLayer::permissive())
        .with_state(state)
}

async fn register(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RegisterRequest>,
) -> Result<Json<RegisterResponse>, (StatusCode, Json<Value>)> {
    debug!("Register request for host: {}", req.ssh_host);
    
    if req.register_token != state.config.register_token {
        error!("Invalid register token");
        return Err((
            StatusCode::UNAUTHORIZED,
            Json(serde_json::json!({"error": "Invalid token"})),
        ));
    }
    
    let write_key_token = Uuid::new_v4().to_string();
    
    let mut tunnel_info = TunnelInfo::new(
        req.instance_id.clone(),
        req.ssh_host,
        req.ssh_port,
        req.ssh_user,
        req.client_pubkey,
        req.labels,
    );
    tunnel_info.write_key_token = Some(write_key_token.clone());
    tunnel_info.status = TunnelStatus::AuthorizingKey;
    
    state.tunnel_manager.add_tunnel(tunnel_info.clone()).await;
    
    info!("Tunnel registered: {}", tunnel_info.tunnel_id);
    
    Ok(Json(RegisterResponse {
        status: "ok".to_string(),
        tunnel_id: tunnel_info.tunnel_id,
        write_key_token,
        instructions: RegisterInstructions {
            authorize_pubkey: true,
            expected_local_port: state.config.forward_target_port,
        },
    }))
}

async fn confirm_key(
    State(state): State<Arc<AppState>>,
    Json(req): Json<ConfirmKeyRequest>,
) -> Result<Json<ConfirmKeyResponse>, (StatusCode, Json<Value>)> {
    debug!("Confirm key request for tunnel: {}", req.tunnel_id);
    
    match state.tunnel_manager.confirm_key(&req.tunnel_id, &req.write_key_token).await {
        Ok(_) => {
            info!("Key confirmed for tunnel: {}", req.tunnel_id);
            Ok(Json(ConfirmKeyResponse {
                status: "ok".to_string(),
            }))
        }
        Err(e) => {
            error!("Failed to confirm key: {}", e);
            Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": e.to_string()})),
            ))
        }
    }
}

async fn heartbeat(
    State(state): State<Arc<AppState>>,
    Json(req): Json<HeartbeatRequest>,
) -> Result<Json<HeartbeatResponse>, (StatusCode, Json<Value>)> {
    debug!("Heartbeat from tunnel: {}", req.tunnel_id);
    
    match state.tunnel_manager.update_heartbeat(&req.tunnel_id, req.labels, req.expose_port).await {
        Ok(_) => Ok(Json(HeartbeatResponse {
            status: "ok".to_string(),
        })),
        Err(e) => {
            error!("Heartbeat failed: {}", e);
            Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": e.to_string()})),
            ))
        }
    }
}

async fn revoke(
    State(state): State<Arc<AppState>>,
    Json(req): Json<RevokeRequest>,
) -> Result<Json<RevokeResponse>, (StatusCode, Json<Value>)> {
    info!("Revoke request for tunnel: {}", req.tunnel_id);
    
    match state.tunnel_manager.revoke_tunnel(&req.tunnel_id).await {
        Ok(_) => Ok(Json(RevokeResponse {
            status: "ok".to_string(),
        })),
        Err(e) => {
            error!("Revoke failed: {}", e);
            Err((
                StatusCode::BAD_REQUEST,
                Json(serde_json::json!({"error": e.to_string()})),
            ))
        }
    }
}

async fn status(
    State(state): State<Arc<AppState>>,
    Query(params): Query<HashMap<String, String>>,
) -> Result<Json<StatusResponse>, (StatusCode, Json<Value>)> {
    let tunnel_id = params.get("tunnel_id").ok_or_else(|| {
        (
            StatusCode::BAD_REQUEST,
            Json(serde_json::json!({"error": "tunnel_id required"})),
        )
    })?;
    
    match state.tunnel_manager.get_status(tunnel_id).await {
        Ok(tunnel_info) => Ok(Json(StatusResponse {
            status: tunnel_info.status,
            last_error: tunnel_info.last_error,
            connected_at: Some(tunnel_info.last_seen.to_rfc3339()),
        })),
        Err(e) => {
            error!("Status query failed: {}", e);
            Err((
                StatusCode::NOT_FOUND,
                Json(serde_json::json!({"error": e.to_string()})),
            ))
        }
    }
}