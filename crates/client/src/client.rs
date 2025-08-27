use std::{collections::HashMap, time::Duration};
use reqwest::Client as HttpClient;
use tokio::time::interval;
use tracing::{debug, info, warn};
use tunnel_common::{
    config::ClientConfig,
    dto::*,
    error::TunnelError,
};

use crate::{auth_script::AuthScript, key_manager::KeyManager};

pub struct TunnelClient {
    config: ClientConfig,
    http_client: HttpClient,
    key_manager: KeyManager,
    auth_script: AuthScript,
    tunnel_id: Option<String>,
}

impl TunnelClient {
    pub fn new(config: ClientConfig) -> Self {
        Self {
            http_client: HttpClient::new(),
            key_manager: KeyManager::new(config.clone()),
            auth_script: AuthScript::new(),
            config,
            tunnel_id: None,
        }
    }
    
    pub async fn register(&mut self) -> Result<(), TunnelError> {
        info!("Starting client registration");
        
        let client_pubkey = self.key_manager.generate_or_load_keypair().await
            .map_err(|e| TunnelError::Ssh(format!("Failed to generate keypair: {}", e)))?;
            
        let request = RegisterRequest {
            register_token: self.config.register_token.clone(),
            instance_id: Some(format!("client-{}", uuid::Uuid::new_v4())),
            ssh_host: self.config.ssh_host.clone(),
            ssh_port: self.config.ssh_port,
            ssh_user: self.config.ssh_user.clone(),
            client_pubkey,
            labels: HashMap::new(),
        };
        
        let url = format!("{}/api/v1/register", self.config.server_base_url);
        let response = self.http_client
            .post(&url)
            .json(&request)
            .send()
            .await
            .map_err(|e| TunnelError::Http(format!("Registration request failed: {}", e)))?;
            
        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(TunnelError::Http(format!("Registration failed: {}", error_text)));
        }
        
        let register_response: RegisterResponse = response
            .json()
            .await
            .map_err(|e| TunnelError::Http(format!("Failed to parse registration response: {}", e)))?;
            
        self.tunnel_id = Some(register_response.tunnel_id.clone());
        info!("Registration successful, tunnel_id: {}", register_response.tunnel_id);
        
        if register_response.instructions.authorize_pubkey {
            self.authorize_key(&register_response.tunnel_id, &register_response.write_key_token).await?;
        }
        
        Ok(())
    }
    
    async fn authorize_key(&self, tunnel_id: &str, write_key_token: &str) -> Result<(), TunnelError> {
        info!("Authorizing public key for tunnel: {}", tunnel_id);
        
        let client_pubkey = self.key_manager.get_public_key().await
            .map_err(|e| TunnelError::Ssh(format!("Failed to get public key: {}", e)))?;
            
        self.auth_script.authorize_key(tunnel_id, &client_pubkey, &self.config.ssh_user).await
            .map_err(|e| TunnelError::Auth(format!("Key authorization failed: {}", e)))?;
            
        let confirm_request = ConfirmKeyRequest {
            tunnel_id: tunnel_id.to_string(),
            write_key_token: write_key_token.to_string(),
        };
        
        let url = format!("{}/api/v1/confirm-key", self.config.server_base_url);
        let response = self.http_client
            .post(&url)
            .json(&confirm_request)
            .send()
            .await
            .map_err(|e| TunnelError::Http(format!("Key confirmation request failed: {}", e)))?;
            
        if !response.status().is_success() {
            let error_text = response.text().await.unwrap_or_default();
            return Err(TunnelError::Http(format!("Key confirmation failed: {}", error_text)));
        }
        
        info!("Key authorization confirmed");
        Ok(())
    }
    
    pub async fn start_heartbeat(&self) -> Result<(), TunnelError> {
        let tunnel_id = self.tunnel_id.as_ref()
            .ok_or_else(|| TunnelError::Config("Client not registered".to_string()))?;
            
        info!("Starting heartbeat for tunnel: {}", tunnel_id);
        
        let mut interval = interval(Duration::from_secs(30));
        let tunnel_id = tunnel_id.clone();
        
        loop {
            interval.tick().await;
            
            let heartbeat_request = HeartbeatRequest {
                tunnel_id: tunnel_id.clone(),
                labels: HashMap::new(),
                expose_port: self.config.expose_local_port,
            };
            
            let url = format!("{}/api/v1/heartbeat", self.config.server_base_url);
            match self.http_client
                .post(&url)
                .json(&heartbeat_request)
                .send()
                .await
            {
                Ok(response) if response.status().is_success() => {
                    debug!("Heartbeat sent successfully");
                }
                Ok(response) => {
                    let error_text = response.text().await.unwrap_or_default();
                    warn!("Heartbeat failed: {}", error_text);
                }
                Err(e) => {
                    warn!("Heartbeat request error: {}", e);
                }
            }
        }
    }
    
    pub async fn run(&mut self) -> Result<(), TunnelError> {
        self.register().await?;
        self.start_heartbeat().await
    }
}