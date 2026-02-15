# 🚀 快速开始：macOS → Windows 键盘共享

**目标**: 在 macOS 上按键，Windows 上执行相同操作

---

## 📋 前置要求

### macOS 端
- ✅ Rust 已安装 (`rustc --version`)
- ✅ 系统版本: macOS 10.15+
- ⚠️ **重要**: 需要授予**辅助功能权限**

### Windows 端  
- ✅ Rust 已安装
- ✅ 系统版本: Windows 10+
- ⚠️ 可能需要管理员权限

---

## 🔧 编译项目

```bash
# 1. 克隆/进入项目目录
cd d:\universityProgram\OmniLink

# 2. 编译项目（macOS 和 Windows 都要执行）
cargo build --release

# 3. 编译示例程序
cargo build --release --examples
```

---

## 🎯 方式一：本地测试（单机模拟）

如果你想在同一台机器上测试功能：

### macOS 上测试
```bash
cargo run --example mvp_local
```

### Windows 上测试
```bash
cargo run --example mvp_local
```

**说明**: 这个模式会在本地捕获键盘并立即注入，仅用于测试单个平台的功能。

---

## 🌐 方式二：网络模式（真实场景）

### 步骤 1: 确认网络连接

确保 macOS 和 Windows 在同一局域网：

```bash
# macOS 上查看 IP
ifconfig | grep "inet "

# Windows 上查看 IP
ipconfig
```

假设：
- macOS IP: `192.168.1.100`
- Windows IP: `192.168.1.101`

---

### 步骤 2: Windows 端启动接收器

在 **Windows 机器**上运行：

```bash
# 进入项目目录
cd D:\universityProgram\OmniLink

# 启动接收端（监听 6379 端口）
cargo run --release --example mvp_network receiver 6379
```

你会看到：
```
╔═══════════════════════════════════════════════════════════╗
║   🔗 OmniLink MVP - 网络版键盘共享                        ║
╚═══════════════════════════════════════════════════════════╝

✅ 模式: 网络接收 + 键盘注入
📡 监听地址: 0.0.0.0:6379

✅ UDP Socket 已绑定到 0.0.0.0:6379
🖱️ 初始化 Windows 键盘注入器
⌨️  等待接收键盘事件...
```

---

### 步骤 3: macOS 端启动发送器

在 **macOS 机器**上运行：

```bash
# 启动发送端（目标是 Windows 的 IP:端口）
cargo run --release --example mvp_network sender 192.168.1.101:6379
```

你会看到：
```
╔═══════════════════════════════════════════════════════════╗
║   🔗 OmniLink MVP - 网络版键盘共享                        ║
╚═══════════════════════════════════════════════════════════╝

✅ 模式: 键盘捕获 + 网络发送
📡 目标地址: 192.168.1.101:6379

✅ UDP Socket 已创建
🎹 键盘监听已启动
💡 提示: 在 系统偏好设置 > 安全性与隐私 > 辅助功能 中授权

开始捕获键盘输入...
```

---

### 步骤 4: 授予 macOS 权限

第一次运行时，macOS 会提示需要权限：

1. 打开 **系统偏好设置**
2. 进入 **安全性与隐私**
3. 选择 **隐私** 标签
4. 选择 **辅助功能**
5. 点击锁图标解锁
6. 添加你的终端应用（Terminal.app 或 iTerm2）
7. 重启程序

---

### 步骤 5: 测试！

现在在 **macOS** 上按键：

- 按下 `a` → Windows 上会输入 `a`
- 按下 `Cmd+C` → Windows 上会执行 `Ctrl+C`（复制）
- 按下 `Cmd+V` → Windows 上会执行 `Ctrl+V`（粘贴）

Windows 端会显示：
```
📥 已接收 10 个事件 (来自 192.168.1.100:xxxxx)
📥 已接收 20 个事件 (来自 192.168.1.100:xxxxx)
```

---

## 🎹 支持的按键

当前版本支持：

### 字母键
✅ A-Z（大小写）

### 数字键
✅ 0-9

### 功能键
✅ Enter/Return  
✅ Escape  
✅ Backspace  
✅ Tab  
✅ Space  

### 修饰键（自动转换）
✅ Cmd (macOS) → Ctrl (Windows)  
✅ Ctrl → Ctrl  
✅ Shift → Shift  
✅ Alt/Option → Alt  

---

## 🎯 实际使用场景

### 场景 1: 复制粘贴
1. macOS 上选中文本
2. 按 `Cmd+C`
3. Windows 会执行复制（剪贴板内容在本地，需要剪贴板同步功能）

### 场景 2: 文本输入
1. 焦点放在 Windows 的任意文本框
2. 在 macOS 上打字
3. Windows 上会实时输入相同内容

### 场景 3: 快捷键操作
1. macOS 按 `Cmd+T`（新标签页）
2. Windows 执行 `Ctrl+T`（在浏览器中打开新标签页）

---

## 🐛 故障排查

### macOS 端问题

**问题**: "键盘监听已启动" 但没反应
- **解决**: 检查辅助功能权限
- **验证**: 系统偏好设置 > 安全性与隐私 > 辅助功能

**问题**: "发送失败: Connection refused"
- **解决**: 确认 Windows 端已启动并监听正确端口
- **验证**: `ping 192.168.1.101`

---

### Windows 端问题

**问题**: "绑定失败: Address already in use"
- **解决**: 端口 6379 被占用，换一个端口
- **验证**: `netstat -ano | findstr 6379`

**问题**: 收到事件但没有注入
- **解决**: 可能需要管理员权限
- **验证**: 以管理员身份运行 PowerShell

---

### 网络问题

**问题**: macOS 发送成功但 Windows 收不到
- **解决**: 检查防火墙设置
- **Windows 防火墙**: 允许端口 6379 入站连接

```powershell
# Windows 防火墙规则（管理员运行）
New-NetFirewallRule -DisplayName "OmniLink" -Direction Inbound -Protocol UDP -LocalPort 6379 -Action Allow
```

---

## 📊 性能指标

**正常情况**:
- 延迟: < 10ms（局域网）
- CPU: < 5%
- 内存: < 50MB
- 网络: < 1KB/s

---

## 🔄 停止程序

在任一端按 `Ctrl+C` 即可停止。

---

## 📝 下一步

当前实现是最小可行版本（MVP），后续可以添加：

1. ✅ **更多按键支持** - F1-F12, 方向键等
2. ✅ **剪贴板同步** - 跨设备复制粘贴
3. ✅ **配置文件** - 保存常用设置
4. ✅ **Web 管理界面** - 图形化配置
5. ✅ **加密通信** - 保护隐私

---

## 🎉 恭喜！

你已经成功实现了 **macOS → Windows 键盘共享**！

现在你可以在 macOS 上工作，同时控制 Windows 机器。

有问题？查看：
- [API_REFERENCES.md](API_REFERENCES.md) - API 文档
- [TECHNICAL_DESIGN.md](TECHNICAL_DESIGN.md) - 技术设计
- [BOTTLENECK_ANALYSIS.md](BOTTLENECK_ANALYSIS.md) - 问题分析
