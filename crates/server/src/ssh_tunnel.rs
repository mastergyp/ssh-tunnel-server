use std::{
    process::Stdio,
    sync::Arc,
    time::Duration,
};
use tokio::{
    process::{Child, Command},
    sync::Mutex,
    time::sleep,
};
use tracing::{debug, error, info, warn};
use tunnel_common::{
    config::ServerConfig,
    error::TunnelError,
    types::TunnelInfo,
};

#[derive(Clone)]
pub struct SshTunnel {
    config: ServerConfig,
    tunnel_info: TunnelInfo,
    process: Arc<Mutex<Option<Child>>>,
}

impl SshTunnel {
    pub fn new(config: ServerConfig, tunnel_info: TunnelInfo) -> Self {
        Self {
            config,
            tunnel_info,
            process: Arc::new(Mutex::new(None)),
        }
    }
    
    pub async fn start(&self) -> Result<(), TunnelError> {
        info!("Starting SSH tunnel for {}", self.tunnel_info.tunnel_id);
        
        let mut retry_delay = self.config.retry_base_ms;
        let mut attempts = 0;
        const MAX_ATTEMPTS: u32 = 5;
        
        while attempts < MAX_ATTEMPTS {
            match self.establish_connection().await {
                Ok(child) => {
                    let mut process = self.process.lock().await;
                    *process = Some(child);
                    info!("SSH tunnel established for {}", self.tunnel_info.tunnel_id);
                    return Ok(());
                }
                Err(e) => {
                    attempts += 1;
                    error!("Attempt {} failed for tunnel {}: {}", attempts, self.tunnel_info.tunnel_id, e);
                    
                    if attempts < MAX_ATTEMPTS {
                        sleep(Duration::from_millis(retry_delay)).await;
                        retry_delay = (retry_delay * 2).min(self.config.retry_max_ms);
                    }
                }
            }
        }
        
        Err(TunnelError::Ssh(format!("Failed to establish tunnel after {} attempts", MAX_ATTEMPTS)))
    }
    
    pub async fn stop(&self) {
        info!("Stopping SSH tunnel for {}", self.tunnel_info.tunnel_id);
        let mut process = self.process.lock().await;
        if let Some(mut child) = process.take() {
            if let Err(e) = child.kill().await {
                warn!("Failed to kill SSH process: {}", e);
            }
            if let Err(e) = child.wait().await {
                warn!("Failed to wait for SSH process: {}", e);
            }
        }
    }
    
    pub async fn restart(&self) -> Result<(), TunnelError> {
        self.stop().await;
        self.start().await
    }
    
    pub async fn is_healthy(&self) -> bool {
        let process = self.process.lock().await;
        match &*process {
            Some(child) => {
                match child.id() {
                    Some(pid) => {
                        let output = Command::new("kill")
                            .args(["-0", &pid.to_string()])
                            .output()
                            .await;
                        output.map(|o| o.status.success()).unwrap_or(false)
                    }
                    None => false,
                }
            }
            None => false,
        }
    }
    
    async fn establish_connection(&self) -> Result<Child, TunnelError> {
        let ssh_cmd = format!(
            "ssh -o ServerAliveInterval={} -o ServerAliveCountMax=3 -o ExitOnForwardFailure=yes -o StrictHostKeyChecking=no -i {} -p {} {}@{} -N -L 0.0.0.0:{}:127.0.0.1:{}",
            self.config.keepalive_interval_secs,
            self.config.server_ssh_key.display(),
            self.tunnel_info.ssh_port,
            self.tunnel_info.ssh_user,
            self.tunnel_info.ssh_host,
            self.config.forward_local_port,
            self.config.forward_target_port
        );
        
        debug!("Executing SSH command for tunnel {}", self.tunnel_info.tunnel_id);
        
        let child = Command::new("bash")
            .args(["-c", &ssh_cmd])
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            .spawn()
            .map_err(|e| TunnelError::Process(format!("Failed to spawn SSH process: {}", e)))?;
            
        sleep(Duration::from_secs(2)).await;
        
        Ok(child)
    }
}