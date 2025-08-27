use serde::Deserialize;
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize)]
pub struct ServerConfig {
    pub bind_addr: String,
    pub forward_local_port: u16,
    pub forward_target_port: u16,
    pub server_ssh_key: PathBuf,
    pub server_ssh_known_hosts: PathBuf,
    pub register_token: String,
    pub retry_base_ms: u64,
    pub retry_max_ms: u64,
    pub keepalive_interval_secs: u64,
}

impl Default for ServerConfig {
    fn default() -> Self {
        Self {
            bind_addr: "0.0.0.0:18080".to_string(),
            forward_local_port: 6006,
            forward_target_port: 6006,
            server_ssh_key: PathBuf::from("/var/lib/tunnel-server/keys/server_id_ed25519"),
            server_ssh_known_hosts: PathBuf::from("/var/lib/tunnel-server/ssh/known_hosts"),
            register_token: "".to_string(),
            retry_base_ms: 1000,
            retry_max_ms: 30000,
            keepalive_interval_secs: 30,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct ClientConfig {
    pub ssh_host: String,
    pub ssh_port: u16,
    pub ssh_user: String,
    pub expose_local_port: u16,
    pub server_base_url: String,
    pub register_token: String,
    pub client_key_dir: PathBuf,
    pub client_key_name: String,
    pub server_one_shot_password: Option<String>,
}

impl Default for ClientConfig {
    fn default() -> Self {
        Self {
            ssh_host: "".to_string(),
            ssh_port: 22,
            ssh_user: "root".to_string(),
            expose_local_port: 6006,
            server_base_url: "http://127.0.0.1:18080".to_string(),
            register_token: "".to_string(),
            client_key_dir: PathBuf::from("/var/lib/tunnel-client/ssh"),
            client_key_name: "id_ed25519_tunnel".to_string(),
            server_one_shot_password: None,
        }
    }
}

impl ServerConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        use std::env;
        
        let mut config = Self::default();
        
        if let Ok(addr) = env::var("BIND_ADDR") {
            config.bind_addr = addr;
        }
        if let Ok(port) = env::var("FORWARD_LOCAL_PORT") {
            config.forward_local_port = port.parse()?;
        }
        if let Ok(port) = env::var("FORWARD_TARGET_PORT") {
            config.forward_target_port = port.parse()?;
        }
        if let Ok(key) = env::var("SERVER_SSH_KEY") {
            config.server_ssh_key = PathBuf::from(key);
        }
        if let Ok(hosts) = env::var("SERVER_SSH_KNOWN_HOSTS") {
            config.server_ssh_known_hosts = PathBuf::from(hosts);
        }
        if let Ok(token) = env::var("REGISTER_TOKEN") {
            config.register_token = token;
        }
        if let Ok(ms) = env::var("RETRY_BASE_MS") {
            config.retry_base_ms = ms.parse()?;
        }
        if let Ok(ms) = env::var("RETRY_MAX_MS") {
            config.retry_max_ms = ms.parse()?;
        }
        if let Ok(secs) = env::var("KEEPALIVE_INTERVAL_SECS") {
            config.keepalive_interval_secs = secs.parse()?;
        }
        
        Ok(config)
    }
}

impl ClientConfig {
    pub fn from_env() -> anyhow::Result<Self> {
        use std::env;
        
        let mut config = Self::default();
        
        if let Ok(host) = env::var("SSH_HOST") {
            config.ssh_host = host;
        }
        if let Ok(port) = env::var("SSH_PORT") {
            config.ssh_port = port.parse()?;
        }
        if let Ok(user) = env::var("SSH_USER") {
            config.ssh_user = user;
        }
        if let Ok(port) = env::var("EXPOSE_LOCAL_PORT") {
            config.expose_local_port = port.parse()?;
        }
        if let Ok(url) = env::var("SERVER_BASE_URL") {
            config.server_base_url = url;
        }
        if let Ok(token) = env::var("REGISTER_TOKEN") {
            config.register_token = token;
        }
        if let Ok(dir) = env::var("CLIENT_KEY_DIR") {
            config.client_key_dir = PathBuf::from(dir);
        }
        if let Ok(name) = env::var("CLIENT_KEY_NAME") {
            config.client_key_name = name;
        }
        config.server_one_shot_password = env::var("SERVER_ONE_SHOT_PASSWORD").ok();
        
        Ok(config)
    }
}