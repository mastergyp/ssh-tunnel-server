use std::path::PathBuf;
use tokio::{fs, process::Command};
use tracing::info;
use tunnel_common::{config::ClientConfig, error::TunnelError};

pub struct KeyManager {
    config: ClientConfig,
}

impl KeyManager {
    pub fn new(config: ClientConfig) -> Self {
        Self { config }
    }
    
    pub async fn generate_or_load_keypair(&self) -> Result<String, TunnelError> {
        let key_dir = &self.config.client_key_dir;
        let private_key_path = key_dir.join(&self.config.client_key_name);
        let public_key_path = key_dir.join(format!("{}.pub", self.config.client_key_name));
        
        if !public_key_path.exists() {
            info!("Generating new SSH keypair");
            self.generate_keypair(&private_key_path, &public_key_path).await?;
        }
        
        let public_key = fs::read_to_string(&public_key_path).await
            .map_err(|e| TunnelError::Io(e))?;
            
        Ok(public_key.trim().to_string())
    }
    
    pub async fn get_public_key(&self) -> Result<String, TunnelError> {
        let public_key_path = self.config.client_key_dir.join(format!("{}.pub", self.config.client_key_name));
        
        if !public_key_path.exists() {
            return Err(TunnelError::Ssh("Public key not found".to_string()));
        }
        
        let public_key = fs::read_to_string(&public_key_path).await
            .map_err(|e| TunnelError::Io(e))?;
            
        Ok(public_key.trim().to_string())
    }
    
    async fn generate_keypair(&self, private_key_path: &PathBuf, public_key_path: &PathBuf) -> Result<(), TunnelError> {
        fs::create_dir_all(&self.config.client_key_dir).await
            .map_err(|e| TunnelError::Io(e))?;
            
        let output = Command::new("ssh-keygen")
            .args([
                "-t", "ed25519",
                "-f", private_key_path.to_str().unwrap(),
                "-N", "",
                "-C", "tunnel-client",
            ])
            .output()
            .await
            .map_err(|e| TunnelError::Process(format!("Failed to run ssh-keygen: {}", e)))?;
            
        if !output.status.success() {
            let stderr = String::from_utf8_lossy(&output.stderr);
            return Err(TunnelError::Process(format!("ssh-keygen failed: {}", stderr)));
        }
        
        Command::new("chmod")
            .args(["600", private_key_path.to_str().unwrap()])
            .output()
            .await
            .map_err(|e| TunnelError::Process(format!("Failed to set private key permissions: {}", e)))?;
            
        Command::new("chmod")
            .args(["644", public_key_path.to_str().unwrap()])
            .output()
            .await
            .map_err(|e| TunnelError::Process(format!("Failed to set public key permissions: {}", e)))?;
            
        info!("SSH keypair generated successfully");
        Ok(())
    }
}