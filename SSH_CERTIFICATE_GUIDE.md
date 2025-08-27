# SSH证书配置指引

## 🔑 证书配置完整流程

### 问题描述
当前服务端连接客户端时需要输入密码，说明SSH密钥认证未正确配置。

## 🔧 解决方案

### 方案一：服务端生成密钥，手动配置客户端（推荐）

#### 1. 服务端操作

```bash
# 1.1 生成服务端SSH密钥对
sudo mkdir -p /var/lib/tunnel-server/keys
sudo ssh-keygen -t ed25519 -f /var/lib/tunnel-server/keys/server_id_ed25519 -N "" -C "tunnel-server@$(hostname)"

# 1.2 设置正确的权限
sudo chown root:root /var/lib/tunnel-server/keys/server_id_ed25519*
sudo chmod 600 /var/lib/tunnel-server/keys/server_id_ed25519
sudo chmod 644 /var/lib/tunnel-server/keys/server_id_ed25519.pub

# 1.3 查看生成的公钥（需要复制到客户端）
sudo cat /var/lib/tunnel-server/keys/server_id_ed25519.pub
```

#### 1.4 服务端配置文件 (/etc/tunnel-server/.env)

```bash
BIND_ADDR=0.0.0.0:18080
FORWARD_LOCAL_PORT=6006
FORWARD_TARGET_PORT=6006

# 确保指向正确的私钥路径
SERVER_SSH_KEY=/var/lib/tunnel-server/keys/server_id_ed25519
SERVER_SSH_KNOWN_HOSTS=/var/lib/tunnel-server/ssh/known_hosts

REGISTER_TOKEN=your_secure_random_token_here
RETRY_BASE_MS=1000
RETRY_MAX_MS=30000
KEEPALIVE_INTERVAL_SECS=30
```

#### 2. 客户端操作

```bash
# 2.1 创建.ssh目录（如果不存在）
mkdir -p ~/.ssh
chmod 700 ~/.ssh

# 2.2 将服务端公钥添加到authorized_keys
# 方法A: 手动编辑
nano ~/.ssh/authorized_keys

# 方法B: 直接追加（推荐）
echo "服务端公钥内容" >> ~/.ssh/authorized_keys

# 2.3 设置正确权限
chmod 600 ~/.ssh/authorized_keys
chown $(whoami):$(whoami) ~/.ssh/authorized_keys
```

#### 2.4 客户端配置文件 (/etc/tunnel-client/.env)

```bash
SSH_HOST=connect.bjc1.seetacloud.com
SSH_PORT=56958
SSH_USER=root  # 确保与authorized_keys所在用户一致
EXPOSE_LOCAL_PORT=6006

SERVER_BASE_URL=http://39.105.149.15:18080
REGISTER_TOKEN=your_secure_random_token_here  # 与服务端保持一致

CLIENT_KEY_DIR=/var/lib/tunnel-client/ssh
CLIENT_KEY_NAME=id_ed25519_tunnel
```

### 方案二：使用程序自动配置（原设计方案）

这是程序设计的自动配置流程：

#### 1. 客户端自动生成密钥并注册

```bash
# 客户端运行注册命令
sudo tunnel-client --config /etc/tunnel-client/.env register
```

程序会自动：
1. 生成ed25519密钥对
2. 向服务端注册并提交公钥
3. 服务端返回授权令牌
4. 客户端将自己的公钥写入本机authorized_keys

#### 2. 服务端确认并建立连接

程序会自动：
1. 服务端接收客户端公钥
2. 客户端确认密钥授权完成
3. 服务端使用SSH连接到客户端
4. 建立端口转发隧道

## 🔍 故障排除

### 检查SSH连接

```bash
# 在服务端测试SSH连接
sudo ssh -i /var/lib/tunnel-server/keys/server_id_ed25519 -p 15406 root@connect.westc.gpuhub.com

# 测试端口转发是否正常工作
sudo ssh -i /var/lib/tunnel-server/keys/server_id_ed25519 -p 15406 root@connect.westc.gpuhub.com -N -L 0.0.0.0:6006:127.0.0.1:6006

# 如果仍需要密码，检查以下项目：
```

### 网络访问问题解决

如果遇到 `curl http://外网IP:6006` 连接被拒绝，但 `curl http://127.0.0.1:6006` 正常：

#### 问题原因
SSH隧道默认只监听本地回环地址(127.0.0.1)，外网无法访问。

#### 解决方案
1. **程序已修复**：最新版本使用 `0.0.0.0:6006` 监听所有接口
2. **手动测试**：
```bash
# 手动建立监听所有接口的隧道
ssh -i /var/lib/tunnel-server/keys/server_id_ed25519 -p 15406 root@connect.westc.gpuhub.com -N -L 0.0.0.0:6006:127.0.0.1:6006
```

3. **检查防火墙**：
```bash
# Ubuntu/Debian
sudo ufw allow 6006
sudo ufw status

# CentOS/RHEL  
sudo firewall-cmd --add-port=6006/tcp --permanent
sudo firewall-cmd --reload
```

4. **验证监听状态**：
```bash
# 应该显示 0.0.0.0:6006 而不是 127.0.0.1:6006
ss -tulpn | grep 6006
netstat -tulpn | grep 6006
```

### 常见问题及解决方案

#### 1. 权限问题
```bash
# 客户端检查权限
ls -la ~/.ssh/
# authorized_keys 应该是 600 权限
# .ssh 目录应该是 700 权限

# 如果权限错误，修复：
chmod 700 ~/.ssh
chmod 600 ~/.ssh/authorized_keys
```

#### 2. SELinux问题（如果启用）
```bash
# 在客户端执行
sudo setsebool -P ssh_sysadm_login on
sudo restorecon -R ~/.ssh
```

#### 3. SSH配置问题
```bash
# 检查客户端SSH配置
sudo nano /etc/ssh/sshd_config

# 确保以下配置正确：
PubkeyAuthentication yes
AuthorizedKeysFile .ssh/authorized_keys
PermitRootLogin yes  # 如果使用root用户

# 重启SSH服务
sudo systemctl restart sshd
```

#### 4. 检查SSH日志
```bash
# 在客户端查看SSH连接日志
sudo tail -f /var/log/auth.log
# 或者
sudo journalctl -u ssh -f
```

## 📋 完整配置检查清单

### 服务端检查清单
- [ ] SSH密钥对已生成在 `/var/lib/tunnel-server/keys/`
- [ ] 私钥权限是600，公钥权限是644
- [ ] 配置文件指向正确的私钥路径
- [ ] 服务端程序有读取私钥的权限

### 客户端检查清单
- [ ] `~/.ssh` 目录权限是700
- [ ] `~/.ssh/authorized_keys` 文件权限是600
- [ ] 服务端公钥已正确添加到 authorized_keys
- [ ] SSH服务允许公钥认证
- [ ] 用户匹配（配置中的SSH_USER与authorized_keys所属用户一致）

## 🚀 快速解决脚本

创建一个快速修复脚本：

```bash
#!/bin/bash
# 服务端执行
echo "=== 服务端SSH密钥配置 ==="
sudo mkdir -p /var/lib/tunnel-server/keys
sudo ssh-keygen -t ed25519 -f /var/lib/tunnel-server/keys/server_id_ed25519 -N "" -C "tunnel-server"
sudo chmod 600 /var/lib/tunnel-server/keys/server_id_ed25519
sudo chmod 644 /var/lib/tunnel-server/keys/server_id_ed25519.pub

echo "请复制以下公钥到客户端："
echo "========================================"
sudo cat /var/lib/tunnel-server/keys/server_id_ed25519.pub
echo "========================================"
```

```bash
#!/bin/bash
# 客户端执行
echo "=== 客户端SSH授权配置 ==="
mkdir -p ~/.ssh
chmod 700 ~/.ssh
touch ~/.ssh/authorized_keys
chmod 600 ~/.ssh/authorized_keys

echo "请输入服务端公钥（完整的一行）："
read server_pubkey
echo "$server_pubkey" >> ~/.ssh/authorized_keys

echo "配置完成！现在测试SSH连接..."
```

## 🔄 验证配置

配置完成后，验证连接：

```bash
# 在服务端测试连接
sudo ssh -i /var/lib/tunnel-server/keys/server_id_ed25519 -p 56958 root@connect.bjc1.seetacloud.com "echo 'SSH connection successful!'"
```

如果不再要求输入密码并显示成功消息，则配置正确。