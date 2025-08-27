use std::{
    collections::HashMap,
    sync::Arc,
    time::Duration,
};
use tokio::{
    sync::{Mutex, RwLock},
    time::interval,
};
use tracing::{error, info, warn};
use tunnel_common::{
    config::ServerConfig,
    dto::TunnelStatus,
    error::TunnelError,
    types::TunnelInfo,
};

use crate::ssh_tunnel::SshTunnel;

#[derive(Clone)]
pub struct TunnelManager {
    config: ServerConfig,
    tunnels: Arc<RwLock<HashMap<String, TunnelInfo>>>,
    active_tunnels: Arc<Mutex<HashMap<String, SshTunnel>>>,
}

impl TunnelManager {
    pub fn new(config: ServerConfig) -> Self {
        Self {
            config,
            tunnels: Arc::new(RwLock::new(HashMap::new())),
            active_tunnels: Arc::new(Mutex::new(HashMap::new())),
        }
    }
    
    pub async fn add_tunnel(&self, tunnel_info: TunnelInfo) {
        let mut tunnels = self.tunnels.write().await;
        tunnels.insert(tunnel_info.tunnel_id.clone(), tunnel_info);
    }
    
    pub async fn confirm_key(&self, tunnel_id: &str, write_key_token: &str) -> Result<(), TunnelError> {
        let mut tunnels = self.tunnels.write().await;
        let tunnel = tunnels
            .get_mut(tunnel_id)
            .ok_or_else(|| TunnelError::TunnelNotFound(tunnel_id.to_string()))?;
            
        if tunnel.write_key_token.as_ref() != Some(&write_key_token.to_string()) {
            return Err(TunnelError::InvalidToken);
        }
        
        tunnel.status = TunnelStatus::Establishing;
        tunnel.write_key_token = None;
        
        let tunnel_clone = tunnel.clone();
        drop(tunnels);
        
        let ssh_tunnel = SshTunnel::new(self.config.clone(), tunnel_clone);
        let mut active = self.active_tunnels.lock().await;
        active.insert(tunnel_id.to_string(), ssh_tunnel.clone());
        drop(active);
        
        let manager = self.clone();
        let tunnel_id = tunnel_id.to_string();
        tokio::spawn(async move {
            if let Err(e) = ssh_tunnel.start().await {
                error!("Failed to start tunnel {}: {}", tunnel_id, e);
                manager.update_tunnel_status(&tunnel_id, TunnelStatus::Down, Some(e.to_string())).await;
            }
        });
        
        Ok(())
    }
    
    pub async fn update_heartbeat(
        &self,
        tunnel_id: &str,
        labels: HashMap<String, String>,
        _expose_port: u16,
    ) -> Result<(), TunnelError> {
        let mut tunnels = self.tunnels.write().await;
        let tunnel = tunnels
            .get_mut(tunnel_id)
            .ok_or_else(|| TunnelError::TunnelNotFound(tunnel_id.to_string()))?;
            
        tunnel.labels = labels;
        tunnel.last_seen = chrono::Utc::now();
        
        Ok(())
    }
    
    pub async fn revoke_tunnel(&self, tunnel_id: &str) -> Result<(), TunnelError> {
        info!("Revoking tunnel: {}", tunnel_id);
        
        let mut active = self.active_tunnels.lock().await;
        if let Some(ssh_tunnel) = active.remove(tunnel_id) {
            ssh_tunnel.stop().await;
        }
        drop(active);
        
        let mut tunnels = self.tunnels.write().await;
        tunnels.remove(tunnel_id);
        
        Ok(())
    }
    
    pub async fn get_status(&self, tunnel_id: &str) -> Result<TunnelInfo, TunnelError> {
        let tunnels = self.tunnels.read().await;
        tunnels
            .get(tunnel_id)
            .cloned()
            .ok_or_else(|| TunnelError::TunnelNotFound(tunnel_id.to_string()))
    }
    
    pub async fn update_tunnel_status(&self, tunnel_id: &str, status: TunnelStatus, error: Option<String>) {
        let mut tunnels = self.tunnels.write().await;
        if let Some(tunnel) = tunnels.get_mut(tunnel_id) {
            tunnel.status = status;
            tunnel.last_error = error;
            tunnel.last_seen = chrono::Utc::now();
        }
    }
    
    pub async fn start_monitoring(&self) {
        let mut interval = interval(Duration::from_secs(self.config.keepalive_interval_secs));
        let manager = self.clone();
        
        tokio::spawn(async move {
            loop {
                interval.tick().await;
                manager.check_tunnel_health().await;
            }
        });
    }
    
    async fn check_tunnel_health(&self) {
        let active = self.active_tunnels.lock().await;
        for (tunnel_id, ssh_tunnel) in active.iter() {
            if !ssh_tunnel.is_healthy().await {
                warn!("Tunnel {} is unhealthy, attempting restart", tunnel_id);
                let manager = self.clone();
                let tunnel_id = tunnel_id.clone();
                let ssh_tunnel = ssh_tunnel.clone();
                
                tokio::spawn(async move {
                    manager.update_tunnel_status(&tunnel_id, TunnelStatus::Reconnecting, None).await;
                    if let Err(e) = ssh_tunnel.restart().await {
                        error!("Failed to restart tunnel {}: {}", tunnel_id, e);
                        manager.update_tunnel_status(&tunnel_id, TunnelStatus::Down, Some(e.to_string())).await;
                    } else {
                        manager.update_tunnel_status(&tunnel_id, TunnelStatus::Up, None).await;
                    }
                });
            }
        }
    }
}