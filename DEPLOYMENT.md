# SSH隧道服务器 - Ubuntu部署指南

## 快速部署

由于交叉编译的复杂性，推荐的部署方式是在Ubuntu服务器上直接编译。

### 方法一：在Ubuntu服务器上编译

在您的Ubuntu服务器上执行以下命令：

```bash
# 1. 安装Rust编译环境
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source ~/.cargo/env

# 2. 安装编译依赖
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libssl-dev

# 3. 下载源码（如果有Git仓库）
git clone <your-repo-url>
cd autodl-server

# 或者上传源码包后解压
# tar -xzf autodl-server.tar.gz
# cd autodl-server

# 4. 编译项目
cargo build --release

# 5. 安装二进制文件
sudo cp target/release/tunnel-server /usr/local/bin/
sudo cp target/release/tunnel-client /usr/local/bin/
sudo chmod +x /usr/local/bin/tunnel-*

# 6. 创建目录结构
sudo mkdir -p /var/lib/tunnel-server/keys
sudo mkdir -p /var/lib/tunnel-server/ssh
sudo mkdir -p /var/lib/tunnel-client/ssh
sudo mkdir -p /etc/tunnel-server
sudo mkdir -p /etc/tunnel-client

# 7. 复制配置文件模板
sudo cp .env.examples/server.env /etc/tunnel-server/.env
sudo cp .env.examples/client.env /etc/tunnel-client/.env
```

### 方法二：使用GitHub Actions自动构建

1. 将代码推送到GitHub仓库
2. GitHub Actions会自动构建Linux二进制文件
3. 从Actions页面下载构建好的二进制文件
4. 上传到Ubuntu服务器并设置权限

### 方法三：使用预构建的Docker镜像

```bash
# 构建Docker镜像
docker build -t ssh-tunnel .

# 运行容器
docker run -d --name tunnel-server \
  -p 18080:18080 \
  -v /path/to/your/config:/etc/tunnel \
  ssh-tunnel tunnel-server --config /etc/tunnel/.env
```

## 配置说明

### 服务器端配置 (/etc/tunnel-server/.env)

```bash
# REST API监听地址
BIND_ADDR=0.0.0.0:18080

# 端口转发配置
FORWARD_LOCAL_PORT=6006      # 服务器暴露的端口
FORWARD_TARGET_PORT=6006     # 客户端目标端口

# SSH密钥路径
SERVER_SSH_KEY=/var/lib/tunnel-server/keys/server_id_ed25519
SERVER_SSH_KNOWN_HOSTS=/var/lib/tunnel-server/ssh/known_hosts

# 认证令牌（与客户端保持一致）
REGISTER_TOKEN=your_very_long_random_token_here_123456789

# 重连设置
RETRY_BASE_MS=1000
RETRY_MAX_MS=30000
KEEPALIVE_INTERVAL_SECS=30
```

### 客户端配置 (/etc/tunnel-client/.env)

```bash
# SSH连接信息
SSH_HOST=connect.bjc1.seetacloud.com
SSH_PORT=56958
SSH_USER=root
EXPOSE_LOCAL_PORT=6006

# 服务器信息
SERVER_BASE_URL=http://39.105.149.15:18080
REGISTER_TOKEN=your_very_long_random_token_here_123456789

# SSH密钥存储路径
CLIENT_KEY_DIR=/var/lib/tunnel-client/ssh
CLIENT_KEY_NAME=id_ed25519_tunnel
```

## 生成SSH密钥

在服务器端：
```bash
# 生成服务器SSH密钥（用于连接到客户端）
ssh-keygen -t ed25519 -f /var/lib/tunnel-server/keys/server_id_ed25519 -N ""
sudo chown root:root /var/lib/tunnel-server/keys/server_id_ed25519*
sudo chmod 600 /var/lib/tunnel-server/keys/server_id_ed25519
sudo chmod 644 /var/lib/tunnel-server/keys/server_id_ed25519.pub
```

## 运行服务

### 直接运行
```bash
# 启动服务器
sudo tunnel-server --config /etc/tunnel-server/.env

# 启动客户端
sudo tunnel-client --config /etc/tunnel-client/.env up
```

### 使用systemd服务

创建服务文件：

服务器端 (/etc/systemd/system/tunnel-server.service)：
```ini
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
```

客户端 (/etc/systemd/system/tunnel-client.service)：
```ini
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
```

启动服务：
```bash
sudo systemctl daemon-reload
sudo systemctl enable tunnel-server
sudo systemctl start tunnel-server
sudo systemctl status tunnel-server

# 对于客户端
sudo systemctl enable tunnel-client
sudo systemctl start tunnel-client
sudo systemctl status tunnel-client
```

## 验证工作

1. 检查服务器API是否响应：
```bash
curl http://localhost:18080/api/v1/status?tunnel_id=test
```

2. 检查客户端是否成功注册：
```bash
sudo journalctl -u tunnel-client -f
```

3. 测试端口转发是否工作：
```bash
curl http://your-server-ip:6006
```

## 故障排除

1. 检查日志：
```bash
sudo journalctl -u tunnel-server -f
sudo journalctl -u tunnel-client -f
```

2. 检查网络连通性：
```bash
telnet your-server-ip 18080
ssh -p 56958 root@connect.bjc1.seetacloud.com
```

3. 检查权限：
```bash
ls -la /var/lib/tunnel-server/keys/
ls -la /var/lib/tunnel-client/ssh/
```

## 安全建议

1. 使用防火墙限制API访问
2. 定期轮换认证令牌
3. 监控SSH连接日志
4. 使用非root用户运行（可选）