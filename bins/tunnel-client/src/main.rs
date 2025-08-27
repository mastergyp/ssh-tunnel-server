use clap::{Arg, Command};
use tracing::{info, error};
use tracing_subscriber;
use tunnel_common::config::ClientConfig;
use tunnel_client::client::TunnelClient;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    tracing_subscriber::fmt::init();
    
    let matches = Command::new("tunnel-client")
        .about("SSH Tunnel Client")
        .arg(Arg::new("config")
            .long("config")
            .value_name("FILE")
            .help("Configuration file path"))
        .subcommand(Command::new("up")
            .about("Register and start heartbeat"))
        .subcommand(Command::new("register")
            .about("Register with server"))
        .get_matches();
        
    if let Some(config_path) = matches.get_one::<String>("config") {
        dotenvy::from_path(config_path)?;
    } else {
        dotenvy::dotenv().ok();
    }
    
    let config = ClientConfig::from_env()?;
    let mut client = TunnelClient::new(config);
    
    match matches.subcommand() {
        Some(("up", _)) => {
            info!("Starting tunnel client");
            if let Err(e) = client.run().await {
                error!("Client error: {}", e);
                std::process::exit(1);
            }
        }
        Some(("register", _)) => {
            info!("Registering with server");
            if let Err(e) = client.register().await {
                error!("Registration failed: {}", e);
                std::process::exit(1);
            }
            info!("Registration completed successfully");
        }
        _ => {
            error!("Please specify a command: up or register");
            std::process::exit(1);
        }
    }
    
    Ok(())
}