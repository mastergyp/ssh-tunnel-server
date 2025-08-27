use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub register_token: String,
    pub instance_id: Option<String>,
    pub ssh_host: String,
    pub ssh_port: u16,
    pub ssh_user: String,
    pub client_pubkey: String,
    pub labels: std::collections::HashMap<String, String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterResponse {
    pub status: String,
    pub tunnel_id: String,
    pub write_key_token: String,
    pub instructions: RegisterInstructions,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RegisterInstructions {
    pub authorize_pubkey: bool,
    pub expected_local_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmKeyRequest {
    pub tunnel_id: String,
    pub write_key_token: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ConfirmKeyResponse {
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatRequest {
    pub tunnel_id: String,
    pub labels: std::collections::HashMap<String, String>,
    pub expose_port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HeartbeatResponse {
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevokeRequest {
    pub tunnel_id: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RevokeResponse {
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StatusResponse {
    pub status: TunnelStatus,
    pub last_error: Option<String>,
    pub connected_at: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TunnelStatus {
    #[serde(rename = "idle")]
    Idle,
    #[serde(rename = "registered")]
    Registered,
    #[serde(rename = "authorizing_key")]
    AuthorizingKey,
    #[serde(rename = "establishing")]
    Establishing,
    #[serde(rename = "up")]
    Up,
    #[serde(rename = "degraded")]
    Degraded,
    #[serde(rename = "reconnecting")]
    Reconnecting,
    #[serde(rename = "down")]
    Down,
}