指引文档（给 LLM 的开发规格）
1. 目标与拓扑

拓扑

Server(ubuntu 公网机器，IP: 39.105.149.15)：常驻服务端进程（bin：tunnel-server）。监听一个 REST 端口，接受“客户端注册/更新隧道参数/密钥”请求；根据注册信息，从 Server 侧主动用 SSH 连接到 Client 侧建立本地端口转发（-L）。

Client(connect.bjc1.seetacloud.com)：短驻或常驻客户端进程（bin：tunnel-client）。启动后向 Server 注册：把自己的 SSH 登录坐标（SSH_HOST, SSH_PORT, SSH_USER）和 可用于免密的公钥提供给 Server，Server 将该公钥写入 Client 机器上的 authorized_keys 或由 Client 自行完成授权（见两种模式），随后 Server 侧发起 SSH 连接，在 Server:6006 上建立到 Client:6006 的透明转发。

最终效果
“任何人访问 Server 的 6006，都会通过隧道访问 Client 的 6006。”

说明：与传统“本地→远程(-R)”不同，这里采用 Server 主动连接 Client 并用 -L 6006:127.0.0.1:6006，满足“我不想在客户端输出服务器的密码；由服务器反向连接我”的诉求。

2. 免密登录与安全模型（两种模式，推荐 A）
A. 推荐：纯公钥免密 + 短期令牌注册

Client 启动时 本地生成一对临时 SSH Key（ed25519），私钥仅保存在 Client 机本地指定路径；

Client 调用 Server 的 /api/v1/register，提交：

ssh_host（如：connect.bjc1.seetacloud.com）

ssh_port（如：56958）

ssh_user（如：root 或受限用户）

client_pubkey（刚生成的公钥，带注释标识）

labels / instance_id（可选标识）

注册鉴权：一次性注册令牌（REGISTER_TOKEN，仅 Server 知道；Client 通过 .env 获取，不在 stdout 打印）

Server 校验令牌后把 client_pubkey 持久化，并准备通过该 Key 登录 Client；

授权公钥到 Client 的 authorized_keys 的两种实现路径：

A1（更安全）：Server 返回一个一次性“写钥令牌 (write_key_token)”；Client 使用本地 root 权限将自己生成的 公钥写入本机 ~/.ssh/authorized_keys（或指定用户）。

Client 仅本机写入，不暴露任何密码；

Server 拿同一把 Key 的公钥就能连过来（因为 Client 已授权）；

避免 Server 在远程“推送”公钥导致权限/目录不一致问题。

A2（备选）：Server 把 client_pubkey 回传给 Client，Client 自己落盘授权；或 Server 以 API 调用要求 Client 执行“授权指令”（由 tunnel-client 将公钥ID写入）。

授权完成后，Server 使用 ssh -i server_side_private_key -p <ssh_port> <ssh_user>@<ssh_host> -N -L 6006:127.0.0.1:6006 建立隧道（私钥可以是 Server 原有 Key；不需要也不应把任何 Server 密码交给 Client）。

该 Key 可设置有效期（Server 端记录），到期后 Server 通知 Client 轮换 Key（Client 重新生成并走 2-5）。

优点：整个过程中 Client 永不接触 Server 的任何密码；隧道建立动作由 Server 发起（“反向连接”）；密钥轮换清晰。

B. 兼容模式：受限密码 + 一次性校验 + 立即切换公钥

若必须用密码完成首次免密铺设：Client .env 中保存 SERVER_ONE_SHOT_PASSWORD，仅用于 第一次辅助授权，绝不打印到日志；Server 触发一次 sshpass 登录后立即改为 公钥登录 并删除密码环境变量（或置过期）。

项目实现上保留此路径，但默认关闭（需 .env 显式启用）。

3. 组件与二进制

tunnel-server（运行在 39.105.149.15 / 你的公网 Ubuntu）

职责：

提供 REST API（注册、心跳、撤销、状态查询）；

管理隧道进程（spawn ssh/autossh 或内置 ssh2 会话）；

保持重连；

持久化客户端条目与 Key 绑定；

统一日志/metrics。

tunnel-client（运行在 connect.bjc1.seetacloud.com）

职责：

.env 读取本机坐标（SSH_HOST/PORT/USER）与注册令牌；

生成/上报 client_pubkey；

按 Server 指令完成“本机授权公钥”；

定时心跳与信息变更上报（端口、标签等，支持动态更新）。

两端都只要一个 bin。脚本逻辑（如系统探测、目录修复、known_hosts 处理）可以以 内嵌 Bash（include_str!）方式注入，由二进制在运行时落盘调用。

4. 配置与 .env 样例
4.1 Client 侧（tunnel-client）
# 必填
SSH_HOST=connect.bjc1.seetacloud.com
SSH_PORT=56958
SSH_USER=root
EXPOSE_LOCAL_PORT=6006

# 注册到 Server 的地址（你的公网 Ubuntu）
SERVER_BASE_URL=http://39.105.149.15:18080
REGISTER_TOKEN=***long_random_token***

# 密钥/落盘路径
CLIENT_KEY_DIR=/var/lib/tunnel-client/ssh
CLIENT_KEY_NAME=id_ed25519_tunnel
# 首次授权的可选一次性密码（禁用则留空）
SERVER_ONE_SHOT_PASSWORD=

4.2 Server 侧（tunnel-server）
# REST 监听
BIND_ADDR=0.0.0.0:18080

# 隧道配置（Server->Client 的本地转发）
FORWARD_LOCAL_PORT=6006     # Server 上要暴露的端口
FORWARD_TARGET_PORT=6006    # Client 上被访问的本地端口（通常 6006）

# Server 自己用于发起 SSH 的私钥（已经能登录到 Client）
SERVER_SSH_KEY=/var/lib/tunnel-server/keys/server_id_ed25519
SERVER_SSH_KNOWN_HOSTS=/var/lib/tunnel-server/ssh/known_hosts

# 注册鉴权
REGISTER_TOKEN=***long_random_token***

# 重连策略
RETRY_BASE_MS=1000
RETRY_MAX_MS=30000
KEEPALIVE_INTERVAL_SECS=30

5. HTTP API 规范（Server 提供）

POST /api/v1/register

描述：Client 上报自身 SSH 坐标与公钥；Server 记录/更新。

请求体（JSON）：

{
  "register_token": "string",
  "instance_id": "string-optional",
  "ssh_host": "connect.bjc1.seetacloud.com",
  "ssh_port": 56958,
  "ssh_user": "root",
  "client_pubkey": "ssh-ed25519 AAAA... client@connect",
  "labels": {"zone": "bjc1", "role": "tensorboard"}
}


响应（JSON）：

{
  "status": "ok",
  "tunnel_id": "uuid",
  "write_key_token": "one-shot-token", 
  "instructions": {
    "authorize_pubkey": true,
    "expected_local_port": 6006
  }
}


语义：返回 write_key_token 供 Client 在本机授权公钥（执行内置脚本），完成后 Client 再调用 /api/v1/confirm-key.

POST /api/v1/confirm-key

请求体：

{ "tunnel_id": "uuid", "write_key_token": "one-shot-token" }


响应：{ "status": "ok" }。Server 随即尝试发起 SSH 隧道，进入“管理/重连”状态。

POST /api/v1/heartbeat

Client 周期性心跳，附带可变信息（端口/标签变更）。

请求体：{ "tunnel_id":"uuid", "labels":{...}, "expose_port":6006 }

POST /api/v1/revoke

撤销某个隧道与对应公钥（Server 停隧道并要求 Client 删除授权条目）。

GET /api/v1/status?tunnel_id=...

查看隧道状态：establishing | up | degraded | reconnecting | down，以及最近错误。

鉴权：所有 POST 需 register_token 或 tunnel_id+签名（简化可先用 register_token）。

6. 隧道建立策略

命令行（外部 ssh，简单稳健）

形如：

ssh -o ServerAliveInterval=30 -o ServerAliveCountMax=3 \
    -o ExitOnForwardFailure=yes \
    -i /var/lib/tunnel-server/keys/server_id_ed25519 \
    -p <SSH_PORT> <SSH_USER>@<SSH_HOST> \
    -N -L <FORWARD_LOCAL_PORT>:127.0.0.1:<FORWARD_TARGET_PORT>


由 tunnel-server 以子进程方式管理；退出即指数回退重试。

可选：autossh
若允许依赖，可用 autossh 替代自管重连；否则在 Rust 内实现 watchdog + 心跳。

7. 动态更新 SSH_HOST / SSH_PORT

Client 再次调用 POST /api/v1/register（带相同 instance_id），Server 覆盖旧坐标并触发：

平滑关闭当前隧道；

用新坐标重建；

状态机从 reconfigure -> establishing -> up。

8. 日志与敏感信息处理

严禁在日志/stdout 打印：密码、私钥、REGISTER_TOKEN、一次性 token。

日志仅打印：tunnel_id、状态、主机掩码（可部分脱敏）、错误码。

.env 加载后立即擦除进程内明文（尽量），或仅驻留在配置结构体，禁止 Debug 派生。

9. 键钥与授权实现细节（Client 侧执行）

由 tunnel-client 内嵌以下 Bash 片段（伪代码）并以 root/目标用户身份执行：

创建 ~/.ssh，权限 700；

确保 authorized_keys 存在，权限 600；

将 client_pubkey 以特定注释（如 tunnel:<tunnel_id>）写入，避免重复；

可选写入 from="39.105.149.15",command="...限制命令..." 等限制字段；

输出仅限“已授权完成”这类非敏感信息。

撤销时按注释行精准删除。

10. Rust 技术选型

公共：tokio（异步）、anyhow/thiserror（错误）、tracing（日志）、serde+serde_json、dotenvy、clap（CLI）。

Server Web：axum or actix-web（REST）、tower（中间件）、sqlx or sled（可选持久化）。

进程管理：tokio::process::Command（管理 ssh 子进程）。

SSH 原生（可选）：ssh2 crate（如不想依赖外部 ssh）。首版建议直接 spawn ssh，更稳。

安全：ring/rand 生成一次性 token。

11. 目录结构（建议）
tunnel/
├─ crates/
│  ├─ common/           # DTO、配置、错误、常量
│  ├─ server/           # axum 服务、状态机、隧道管理器
│  └─ client/           # 注册、心跳、授权脚本落盘/执行
├─ bins/
│  ├─ tunnel-server/    # main.rs（调用 crates/server）
│  └─ tunnel-client/    # main.rs（调用 crates/client）
├─ scripts/             # （仅开发时）参考脚本，最终会内嵌
└─ .env.examples/
   ├─ client.env
   └─ server.env

12. 状态机与重连

Idle -> Registered -> AuthorizingKey -> Establishing -> Up -> (Error->Reconnecting->Establishing)

失败场景（网络/密钥/权限/端口占用）均进入 Reconnecting，指数退避，日志记录最后 N 个错误。

13. CLI 示例
Server 侧
# 运行
tunnel-server --config /etc/tunnel-server/.env

# 查询状态（可在 REST 之外提供本地命令）
tunnel-server status --tunnel-id <uuid>

Client 侧
# 首次注册 + 授权 + 心跳
tunnel-client --config /etc/tunnel-client/.env register
tunnel-client --config /etc/tunnel-client/.env authorize
tunnel-client --config /etc/tunnel-client/.env heartbeat --watch


也可做成单命令：tunnel-client up（内部顺序执行 register→authorize→heartbeat）。

14. Systemd 服务（两端）
/etc/systemd/system/tunnel-server.service
[Unit]
Description=Tunnel Server
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/tunnel-server --config /etc/tunnel-server/.env
Restart=always
RestartSec=3
User=root
AmbientCapabilities=CAP_NET_BIND_SERVICE

[Install]
WantedBy=multi-user.target

/etc/systemd/system/tunnel-client.service
[Unit]
Description=Tunnel Client
After=network-online.target
Wants=network-online.target

[Service]
ExecStart=/usr/local/bin/tunnel-client --config /etc/tunnel-client/.env up
Restart=always
RestartSec=5
User=root

[Install]
WantedBy=multi-user.target

15. 动态更新（你提出的“POST 数据表修改配置”）

Client 将新的 SSH_HOST/SSH_PORT/SSH_USER 贴到 /api/v1/register（含 instance_id），Server 自动滚动重建隧道；

若希望从 Server 侧下发更新到 Client：增加 POST /api/v1/push-config，Client 收到后写入本地 .env 并触发一次 register；

冲突解决：以最后写入时间为准（含 updated_at）。

16. 安全加固建议

Server 的 REST 端口仅对内网或加反向代理 + mTLS；

注册与确认接口必须带 REGISTER_TOKEN 或 HMAC 签名；

authorized_keys 里为该用途单独用户（非 root），限制：from="<Server_IP>"、permitopen="127.0.0.1:6006"；

日志脱敏；

Key 轮换：比如每 30 天触发一次 client_pubkey 重新生成与授权；

端口占用自检：Server 启隧道前检查 6006 是否被占用。

17. 构建与发布

目标：x86_64-unknown-linux-gnu（Ubuntu 64-bit）

rustup target add x86_64-unknown-linux-gnu
cargo build --release --target x86_64-unknown-linux-gnu


产物：target/x86_64-unknown-linux-gnu/release/tunnel-server、tunnel-client

打包：二进制 + .env.example + systemd 单元文件

内嵌 Bash：使用 include_str! 把授权脚本编译进二进制，运行时落盘到 /tmp（加 chmod 700）后执行。

18. 测试用例（验收）

首连：Client 生成 Key → 注册 → 授权 → Server 建立 -L 6006 → curl http://39.105.149.15:6006 能访问到 Client 的 6006（如 TensorBoard）。

掉线重连：断开网络或杀掉 ssh 进程，观察 Server 3~30s 内重建成功。

动态更新：Client 修改 .env 中 SSH_PORT，调用 register → Server 平滑重建。

密钥轮换：触发 client 重新生成公钥；旧 key 撤销，隧道不间断。

权限校验：authorized_keys 中仅含 tunnel:<tunnel_id> 行；撤销后该行消失。

脱敏：日志不出现任何密码/私钥/token 明文。

19. 最小交互脚本（供 LLM 参考生成）

Client 授权片段（内嵌）示意：

#!/usr/bin/env bash
set -euo pipefail
USER_HOME="$(getent passwd "$TARGET_USER" | cut -d: -f6)"
SSH_DIR="$USER_HOME/.ssh"
AUTH_KEYS="$SSH_DIR/authorized_keys"

mkdir -p "$SSH_DIR"; chmod 700 "$SSH_DIR"; chown "$TARGET_USER":"$TARGET_USER" "$SSH_DIR"
touch "$AUTH_KEYS"; chmod 600 "$AUTH_KEYS"; chown "$TARGET_USER":"$TARGET_USER" "$AUTH_KEYS"

# 去重写入（按注释标识）
grep -v 'tunnel:'"$TUNNEL_ID"'$' "$AUTH_KEYS" > "$AUTH_KEYS.tmp" || true
mv "$AUTH_KEYS.tmp" "$AUTH_KEYS"
echo "$PUBKEY tunnel:$TUNNEL_ID" >> "$AUTH_KEYS"
echo "authorized"


Server 启隧道命令模板：

ssh -o ServerAliveInterval=30 -o ServerAliveCountMax=3 \
    -o ExitOnForwardFailure=yes \
    -i /var/lib/tunnel-server/keys/server_id_ed25519 \
    -p {ssh_port} {ssh_user}@{ssh_host} \
    -N -L {local_port}:127.0.0.1:{target_port}

20. 兼容你现有 bash 守护脚本

如需沿用 bash /usr/local/bin/ssh_tunnel_daemon.sh daemon 方案：

由 tunnel-server 在注册成功后，动态生成该脚本的 配置段（SSH_HOST/SSH_PORT）并重启守护；

或直接弃用脚本，由 tunnel-server 原生管理 ssh 子进程（推荐）。

21. 交付期望（请 LLM 实现）

两个可执行文件：tunnel-server、tunnel-client；

完整 Rust 代码、Cargo 配置、.env.example、systemd 单元、README；

内嵌授权脚本；

默认启用 公钥免密模式 (A)，兼容 一次性密码过渡(B) 但默认关闭；

端到端集成测试（可使用 mockito 模拟）与基本单元测试。

如果你要，我也可以基于这份规格，直接帮你生成第一版代码骨架（axum + tokio + 子进程管控 ssh），以及可运行的最小版本。