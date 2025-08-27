# 🚀 GitHub Actions 编译 Ubuntu 二进制文件

## 📋 完整流程

### 1️⃣ 创建GitHub仓库

1. 访问 https://github.com/new
2. 填写仓库信息：
   - Repository name: `ssh-tunnel-server`
   - Description: `SSH tunnel server with auto-reconnect functionality`
   - 选择 `Public` 或 `Private`
   - 不要初始化README、.gitignore或license（我们已经有了）

### 2️⃣ 推送代码到GitHub

复制仓库URL后，在终端执行：

```bash
# 添加远程仓库（替换YOUR_USERNAME和YOUR_REPO）
git remote add origin https://github.com/YOUR_USERNAME/YOUR_REPO.git

# 推送到main分支
git branch -M main
git push -u origin main
```

### 3️⃣ 触发GitHub Actions构建

推送代码后，GitHub Actions会自动触发两个构建任务：

1. **动态链接版本** (`linux-binaries`)
   - 适用于有完整glibc的Ubuntu系统
   - 文件更小，启动更快
   
2. **静态链接版本** (`linux-static-binaries`) 
   - 完全静态链接，不依赖系统库
   - 适用于任何Linux发行版

### 4️⃣ 查看构建进度

1. 进入你的GitHub仓库
2. 点击 **Actions** 标签页
3. 你会看到 "Build Linux Binaries" 工作流正在运行

### 5️⃣ 下载编译好的二进制文件

构建完成后：

1. 点击最新的构建记录
2. 滚动到页面底部的 **Artifacts** 部分
3. 下载以下文件之一：
   - `linux-binaries` - 动态链接版本
   - `linux-static-binaries` - 静态链接版本

### 6️⃣ 部署到Ubuntu服务器

下载后的文件是zip压缩包，解压后包含：
- `tunnel-server` - 服务器端程序
- `tunnel-client` - 客户端程序

**部署步骤：**

```bash
# 上传到服务器
scp tunnel-server tunnel-client root@your-server:/usr/local/bin/

# 设置权限
sudo chmod +x /usr/local/bin/tunnel-*

# 创建配置目录
sudo mkdir -p /var/lib/tunnel-{server,client}/{keys,ssh}
sudo mkdir -p /etc/tunnel-{server,client}

# 生成SSH密钥
sudo ssh-keygen -t ed25519 -f /var/lib/tunnel-server/keys/server_id_ed25519 -N ""
```

## 🔧 配置文件

### 服务器配置 (/etc/tunnel-server/.env)
```bash
BIND_ADDR=0.0.0.0:18080
FORWARD_LOCAL_PORT=6006
FORWARD_TARGET_PORT=6006
SERVER_SSH_KEY=/var/lib/tunnel-server/keys/server_id_ed25519
SERVER_SSH_KNOWN_HOSTS=/var/lib/tunnel-server/ssh/known_hosts
REGISTER_TOKEN=your_secure_random_token_here
RETRY_BASE_MS=1000
RETRY_MAX_MS=30000
KEEPALIVE_INTERVAL_SECS=30
```

### 客户端配置 (/etc/tunnel-client/.env)
```bash
SSH_HOST=connect.bjc1.seetacloud.com
SSH_PORT=56958
SSH_USER=root
EXPOSE_LOCAL_PORT=6006
SERVER_BASE_URL=http://39.105.149.15:18080
REGISTER_TOKEN=your_secure_random_token_here
CLIENT_KEY_DIR=/var/lib/tunnel-client/ssh
CLIENT_KEY_NAME=id_ed25519_tunnel
```

## 🔄 自动重新编译

每次你推送新代码到main分支，GitHub Actions都会自动重新编译二进制文件。

你也可以手动触发构建：
1. 进入GitHub仓库的Actions页面
2. 选择"Build Linux Binaries"工作流
3. 点击"Run workflow"按钮

## 📊 构建状态

在README中添加构建状态徽章：

```markdown
![Build Status](https://github.com/YOUR_USERNAME/YOUR_REPO/workflows/Build%20Linux%20Binaries/badge.svg)
```

## 🐛 故障排除

如果构建失败：

1. 检查Actions标签页中的错误日志
2. 常见问题：
   - **依赖问题**：检查Cargo.toml中的依赖版本
   - **权限问题**：确保仓库设置允许Actions运行
   - **网络问题**：重新运行工作流

## ⚡ 快速开始命令

```bash
# 1. 创建GitHub仓库后，执行：
git remote add origin https://github.com/YOUR_USERNAME/YOUR_REPO.git
git branch -M main  
git push -u origin main

# 2. 等待编译完成（约5-10分钟）

# 3. 下载二进制文件并部署：
# 从GitHub Actions下载，然后：
scp tunnel-* root@your-server:/usr/local/bin/
ssh root@your-server "chmod +x /usr/local/bin/tunnel-*"
```

现在你的代码已经准备好推送到GitHub并自动编译Linux二进制文件了！🎉