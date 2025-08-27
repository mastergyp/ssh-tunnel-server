# SSH Tunnel Server - 最小化实现

这是一个实现了自动重连功能的SSH隧道服务器，支持Server主动连接Client的反向隧道模式。

## 功能特性

- ✅ Server端主动连接Client建立SSH隧道
- ✅ 基于公钥的免密认证
- ✅ 自动重连机制
- ✅ HTTP API管理接口
- ✅ 端口转发（Server:6006 -> Client:6006）
- ✅ 客户端注册和心跳监控

## 项目结构

```
├── crates/
│   ├── common/           # 共同数据结构和配置
│   ├── server/           # Server端实现
│   └── client/           # Client端实现
├── bins/
│   ├── tunnel-server/    # Server端可执行程序
│   └── tunnel-client/    # Client端可执行程序
└── .env.examples/        # 配置文件示例
```

## 快速开始

### 1. 编译项目

```bash
cargo build --release
```

编译后的可执行文件位于：
- `target/release/tunnel-server`
- `target/release/tunnel-client`

### 2. 服务器端设置

1. 复制配置文件：
```bash
cp .env.examples/server.env .env
```

2. 编辑`.env`文件，设置必要的配置：
```bash
# 修改以下配置
REGISTER_TOKEN=your_long_random_token_here
```

3. 生成Server端SSH密钥（如果还没有）：
```bash
mkdir -p /var/lib/tunnel-server/keys
ssh-keygen -t ed25519 -f /var/lib/tunnel-server/keys/server_id_ed25519 -N ""
```

4. 启动服务器：
```bash
./target/release/tunnel-server --config .env
```

### 3. 客户端设置

1. 在客户端机器上复制配置文件：
```bash
cp .env.examples/client.env .env
```

2. 编辑`.env`文件：
```bash
SSH_HOST=your.client.hostname.com
SSH_PORT=22
SSH_USER=root
SERVER_BASE_URL=http://your-server-ip:18080
REGISTER_TOKEN=your_long_random_token_here  # 与服务器端相同
```

3. 启动客户端：
```bash
./target/release/tunnel-client --config .env up
```

## 工作流程

1. **客户端注册**: Client生成SSH密钥对，向Server注册
2. **密钥授权**: Client将公钥写入本机的`authorized_keys`
3. **隧道建立**: Server使用SSH连接到Client，建立端口转发
4. **持续监控**: 双方通过心跳和健康检查维持连接
5. **自动重连**: 连接断开时自动尝试重新建立

## API 接口

Server提供以下HTTP API：

- `POST /api/v1/register` - 客户端注册
- `POST /api/v1/confirm-key` - 确认密钥授权
- `POST /api/v1/heartbeat` - 心跳上报
- `POST /api/v1/revoke` - 撤销隧道
- `GET /api/v1/status` - 查询状态

## 测试验证

隧道建立成功后，访问服务器的6006端口：
```bash
curl http://your-server-ip:6006
```
应该能访问到客户端机器上6006端口的服务。

## 兼容性

项目包含原有的bash守护脚本`ssh_tunnel_daemon.sh`，可以作为传统方式使用：
```bash
bash ssh_tunnel_daemon.sh daemon
```

## 日志和监控

- Server端日志会显示隧道状态变化
- Client端会定期发送心跳
- 连接失败时会自动重试，使用指数退避策略

## 安全考虑

- 使用ed25519密钥算法
- 注册令牌验证
- SSH连接参数经过安全配置
- 敏感信息不会输出到日志