pub const API_VERSION: &str = "v1";
pub const DEFAULT_SSH_PORT: u16 = 22;
pub const DEFAULT_FORWARD_PORT: u16 = 6006;
pub const MAX_RETRY_ATTEMPTS: u32 = 10;
pub const KEY_ROTATION_DAYS: u64 = 30;

pub const AUTHORIZE_SCRIPT: &str = r#"#!/usr/bin/env bash
set -euo pipefail

TUNNEL_ID="$1"
PUBKEY="$2"
TARGET_USER="${3:-root}"

USER_HOME="$(getent passwd "$TARGET_USER" | cut -d: -f6)"
SSH_DIR="$USER_HOME/.ssh"
AUTH_KEYS="$SSH_DIR/authorized_keys"

mkdir -p "$SSH_DIR"
chmod 700 "$SSH_DIR"
chown "$TARGET_USER":"$TARGET_USER" "$SSH_DIR"

touch "$AUTH_KEYS"
chmod 600 "$AUTH_KEYS"
chown "$TARGET_USER":"$TARGET_USER" "$AUTH_KEYS"

grep -v 'tunnel:'"$TUNNEL_ID"'$' "$AUTH_KEYS" > "$AUTH_KEYS.tmp" || true
mv "$AUTH_KEYS.tmp" "$AUTH_KEYS"
echo "$PUBKEY tunnel:$TUNNEL_ID" >> "$AUTH_KEYS"
echo "authorized"
"#;