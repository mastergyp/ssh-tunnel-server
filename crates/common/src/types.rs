use uuid::Uuid;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use crate::dto::TunnelStatus;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TunnelInfo {
    pub tunnel_id: String,
    pub instance_id: Option<String>,
    pub ssh_host: String,
    pub ssh_port: u16,
    pub ssh_user: String,
    pub client_pubkey: String,
    pub labels: HashMap<String, String>,
    pub status: TunnelStatus,
    pub write_key_token: Option<String>,
    pub created_at: chrono::DateTime<chrono::Utc>,
    pub last_seen: chrono::DateTime<chrono::Utc>,
    pub last_error: Option<String>,
}

impl TunnelInfo {
    pub fn new(
        instance_id: Option<String>,
        ssh_host: String,
        ssh_port: u16,
        ssh_user: String,
        client_pubkey: String,
        labels: HashMap<String, String>,
    ) -> Self {
        let now = chrono::Utc::now();
        Self {
            tunnel_id: Uuid::new_v4().to_string(),
            instance_id,
            ssh_host,
            ssh_port,
            ssh_user,
            client_pubkey,
            labels,
            status: TunnelStatus::Registered,
            write_key_token: None,
            created_at: now,
            last_seen: now,
            last_error: None,
        }
    }
}