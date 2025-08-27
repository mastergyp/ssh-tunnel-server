use clap::{Arg, Command};
use std::sync::Arc;
use tokio::net::TcpListener;
use tracing::{info, error};
use tracing_subscriber;
use tunnel_common::config::ServerConfig;
use tunnel_server::{api::{create_router, AppState}, tunnel_manager::TunnelManager};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    
    let matches = Command::new("tunnel-server")
        .about("SSH Tunnel Server")
        .arg(Arg::new("config")
            .long("config")
            .value_name("FILE")
            .help("Configuration file path"))
        .get_matches();
        
    if let Some(config_path) = matches.get_one::<String>("config") {
        dotenvy::from_path(config_path)?;
    } else {
        dotenvy::dotenv().ok();
    }
    
    let config = ServerConfig::from_env()?;
    info!("Server starting on {}", config.bind_addr);
    
    let tunnel_manager = TunnelManager::new(config.clone());
    tunnel_manager.start_monitoring().await;
    
    let state = Arc::new(AppState {
        config: config.clone(),
        tunnel_manager,
    });
    
    let app = create_router(state);
    let listener = TcpListener::bind(&config.bind_addr).await?;
    
    info!("Server listening on {}", config.bind_addr);
    axum::serve(listener, app).await?;
    
    Ok(())
}