#!/bin/bash
#
# SSH Tunnel Server - Ubuntu Quick Install Script
# 
# This script will install and configure the SSH tunnel server on Ubuntu
#

set -e

echo "=== SSH Tunnel Server - Ubuntu Installation ==="
echo ""

# Check if running on Ubuntu/Debian
if ! command -v apt-get >/dev/null 2>&1; then
    echo "❌ This script is designed for Ubuntu/Debian systems"
    echo "Please install manually or use a different method"
    exit 1
fi

# Check if running as root
if [ "$EUID" -ne 0 ]; then
    echo "Please run this script as root (use sudo)"
    exit 1
fi

echo "📦 Installing system dependencies..."
apt-get update
apt-get install -y build-essential pkg-config libssl-dev curl

echo "🦀 Installing Rust..."
if ! command -v cargo >/dev/null 2>&1; then
    # Install Rust for the current user (will need to be re-run for the service user)
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    source ~/.cargo/env
    
    # Add cargo to PATH for all users
    echo 'export PATH="$HOME/.cargo/bin:$PATH"' >> /etc/profile
else
    echo "Rust is already installed"
fi

# Ensure Rust is available
export PATH="$HOME/.cargo/bin:$PATH"

if [ ! -f "Cargo.toml" ]; then
    echo "❌ Cargo.toml not found. Please run this script from the project directory."
    exit 1
fi

echo "🔨 Building project..."
cargo build --release

echo "📋 Installing binaries..."
cp target/release/tunnel-server /usr/local/bin/
cp target/release/tunnel-client /usr/local/bin/
chmod +x /usr/local/bin/tunnel-*

echo "📁 Creating directories..."
mkdir -p /var/lib/tunnel-server/keys
mkdir -p /var/lib/tunnel-server/ssh
mkdir -p /var/lib/tunnel-client/ssh
mkdir -p /etc/tunnel-server
mkdir -p /etc/tunnel-client

echo "⚙️  Installing configuration templates..."
cp .env.examples/server.env /etc/tunnel-server/.env.template
cp .env.examples/client.env /etc/tunnel-client/.env.template

echo "🔑 Generating SSH keys..."
if [ ! -f "/var/lib/tunnel-server/keys/server_id_ed25519" ]; then
    ssh-keygen -t ed25519 -f /var/lib/tunnel-server/keys/server_id_ed25519 -N "" -C "tunnel-server"
    chown root:root /var/lib/tunnel-server/keys/server_id_ed25519*
    chmod 600 /var/lib/tunnel-server/keys/server_id_ed25519
    chmod 644 /var/lib/tunnel-server/keys/server_id_ed25519.pub
    echo "✓ SSH keys generated"
else
    echo "✓ SSH keys already exist"
fi

echo "🔧 Installing systemd services..."
cat > /etc/systemd/system/tunnel-server.service << 'EOF'
[Unit]
Description=SSH Tunnel Server
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart=/usr/local/bin/tunnel-server --config /etc/tunnel-server/.env
Restart=always
RestartSec=3
User=root
WorkingDirectory=/var/lib/tunnel-server

[Install]
WantedBy=multi-user.target
EOF

cat > /etc/systemd/system/tunnel-client.service << 'EOF'
[Unit]
Description=SSH Tunnel Client
After=network-online.target
Wants=network-online.target

[Service]
Type=simple
ExecStart=/usr/local/bin/tunnel-client --config /etc/tunnel-client/.env up
Restart=always
RestartSec=5
User=root
WorkingDirectory=/var/lib/tunnel-client

[Install]
WantedBy=multi-user.target
EOF

systemctl daemon-reload

echo ""
echo "🎉 Installation completed!"
echo ""
echo "Next steps:"
echo "1. Edit /etc/tunnel-server/.env.template and save as /etc/tunnel-server/.env"
echo "2. Edit /etc/tunnel-client/.env.template and save as /etc/tunnel-client/.env"
echo "3. Generate a secure REGISTER_TOKEN and use the same value in both files"
echo ""
echo "To start the services:"
echo "  sudo systemctl start tunnel-server"
echo "  sudo systemctl start tunnel-client"
echo ""
echo "To enable auto-start on boot:"
echo "  sudo systemctl enable tunnel-server"
echo "  sudo systemctl enable tunnel-client"
echo ""
echo "To view logs:"
echo "  sudo journalctl -u tunnel-server -f"
echo "  sudo journalctl -u tunnel-client -f"
echo ""
echo "Configuration templates are in:"
echo "  /etc/tunnel-server/.env.template"
echo "  /etc/tunnel-client/.env.template"
echo ""
echo "For detailed setup instructions, see DEPLOYMENT.md"