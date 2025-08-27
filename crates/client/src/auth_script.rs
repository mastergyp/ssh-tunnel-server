use std::fs::Permissions;
use std::os::unix::fs::PermissionsExt;
use tokio::{fs, process::Command};
use tracing::info;
use tunnel_common::{constants::AUTHORIZE_SCRIPT, error::TunnelError};

pub struct AuthScript;

impl AuthScript {
    pub fn new() -> Self {
        Self
    }
    
    pub async fn authorize_key(&self, tunnel_id: &str, pubkey: &str, target_user: &str) -> Result<(), TunnelError> {
        info!("Authorizing key for tunnel: {}", tunnel_id);
        
        let script_path = format!("/tmp/authorize_tunnel_{}.sh", tunnel_id);
        
        fs::write(&script_path, AUTHORIZE_SCRIPT).await
            .map_err(|e| TunnelError::Io(e))?;
            
        fs::set_permissions(&script_path, Permissions::from_mode(0o700)).await
            .map_err(|e| TunnelError::Io(e))?;
            
        let output = Command::new("bash")
            .args([&script_path, tunnel_id, pubkey, target_user])
            .output()
            .await
            .map_err(|e| TunnelError::Process(format!("Failed to run authorization script: {}", e)))?;
            
        fs::remove_file(&script_path).await.ok();
        
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(TunnelError::Auth(format!("Authorization script failed: {}", stderr)));
        }
        
        let stdout = String::from_utf8_lossy(&output.stdout);
        if !stdout.contains("authorized") {
            return Err(TunnelError::Auth("Key authorization did not complete successfully".to_string()));
        }
        
        info!("Key authorized successfully for tunnel: {}", tunnel_id);
        Ok(())
    }
}