
#!/bin/bash

# SSH隧道守护脚本
# 配置参数
LOCAL_PORT="6006"
SSH_HOST="root@connect.bjc1.seetacloud.com"
SSH_PORT="56958"
REMOTE_PORT="6006"
PID_FILE="/tmp/ssh_tunnel.pid"
LOG_FILE="/tmp/ssh_tunnel.log"
SCRIPT_NAME="ssh_tunnel_daemon"

# 创建日志目录
mkdir -p $(dirname $LOG_FILE)

# 日志函数
log() {
    echo "$(date '+%Y-%m-%d %H:%M:%S') - $1" >> $LOG_FILE
}

# 检查隧道是否运行
is_tunnel_running() {
    if [ -f "$PID_FILE" ]; then
        local pid=$(cat $PID_FILE)
        if ps -p $pid > /dev/null 2>&1; then
            # 检查是否真的是我们的SSH进程
            if ps -p $pid -o args= | grep -q "ssh.*-L.*$LOCAL_PORT.*$SSH_HOST.*$SSH_PORT"; then
                return 0
            fi
        fi
    fi
    return 1
}

# 启动隧道
start_tunnel() {
    if is_tunnel_running; then
        echo "SSH隧道已经在运行中"
        log "隧道已经在运行中"
        return 0
    fi

    echo "启动SSH隧道..."
    log "启动SSH隧道: $SSH_HOST:$SSH_PORT -> localhost:$LOCAL_PORT"

    # 使用nohup启动SSH隧道
    nohup ssh -CNg -o ServerAliveInterval=60 -o ServerAliveCountMax=3 \
        -L $LOCAL_PORT:127.0.0.1:$REMOTE_PORT $SSH_HOST -p $SSH_PORT \
        > /dev/null 2>&1 &

    local ssh_pid=$!
    echo $ssh_pid > $PID_FILE

    # 等待一下检查是否启动成功
    sleep 3
    if is_tunnel_running; then
        echo "SSH隧道启动成功 (PID: $ssh_pid)"
        log "隧道启动成功 (PID: $ssh_pid)"
        return 0
    else
        echo "SSH隧道启动失败"
        log "隧道启动失败"
        rm -f $PID_FILE
        return 1
    fi
}

# 重启隧道
restart_tunnel() {
    echo "重启SSH隧道..."
    log "重启隧道"
    stop_tunnel
    sleep 2
    start_tunnel
}

# 检查状态
status_tunnel() {
    if is_tunnel_running; then
        local pid=$(cat $PID_FILE)
        echo "SSH隧道正在运行 (PID: $pid)"
        echo "端口转发: localhost:$LOCAL_PORT -> $SSH_HOST:$REMOTE_PORT"
        # 检查端口是否真的在监听
        if netstat -tlnp 2>/dev/null | grep -q ":$LOCAL_PORT "; then
            echo "端口 $LOCAL_PORT 正在监听"
        else
            echo "警告: 端口 $LOCAL_PORT 未在监听"
        fi
    else
        echo "SSH隧道未运行"
    fi
}

# 守护模式
daemon_mode() {
    log "启动守护模式"
    echo "SSH隧道守护进程已启动，日志文件: $LOG_FILE"

    while true; do
        if ! is_tunnel_running; then
            log "检测到隧道断开，尝试重新连接..."
            start_tunnel
        fi
        sleep 30  # 每30秒检查一次
    done
}

# 主程序
case "$1" in
    start)
        start_tunnel
        ;;
    stop)
        stop_tunnel
        ;;
    restart)
        restart_tunnel
        ;;
    status)
        status_tunnel
        ;;
    daemon)
        daemon_mode
        ;;
    *)
        echo "使用方法: $0 {start|stop|restart|status|daemon}"
        echo ""
        echo "  start   - 启动SSH隧道"
        echo "  stop    - 停止SSH隧道"
        echo "  restart - 重启SSH隧道"
        echo "  status  - 查看隧道状态"
        echo "  daemon  - 守护模式(自动重连)"
        echo ""
        echo "当前配置:"
        echo "  SSH服务器: $SSH_HOST"
        echo "  SSH端口: $SSH_PORT"
        echo "  本地端口: $LOCAL_PORT"
        echo "  远程端口: $REMOTE_PORT"
        exit 1
        ;;
esac
