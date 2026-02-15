# OmniLink

**A lightweight, peer-to-peer keyboard and clipboard sharing tool for multi-device control across macOS, Windows, and Linux.**

🔥 *Build once, control everywhere — seamlessly share inputs across your devices in a local network or Tailscale VPN.*

---

## 📋 Table of Contents

- [Overview](#overview)
- [Key Features & MVP Scope](#key-features--mvp-scope)
- [System Architecture](#system-architecture)
- [Requirements](#requirements)
- [Quick Start](#quick-start)
- [Usage Guide](#usage-guide)
- [Configuration](#configuration)
- [Development](#development)
- [Roadmap](#roadmap)

---

## Overview

`OmniLink` is a **peer-to-peer, semantically-mapped input sharing system** designed for developers who work across multiple machines. Instead of switching between devices, simply select your target device and your keyboard inputs are unified and executed seamlessly.

### Core Design Philosophy

```
🖥️ macOS ⇄ 🪟 Windows ⇄ 🐧 Linux
    (full bidirectional)
```

- **No Master-Slave**: Every device can control any other device
- **Intelligent Mapping**: Inputs are converted to a unified semantic layer before target-specific execution
- **LAN + Tailscale Ready**: Works in local networks or with virtual network tools like Tailscale
- **Simple Web UI**: Configure devices, name them, and manage mappings from a browser

---

## Key Features & MVP Scope

### ✅ MVP Phase 1 (Current)

| Feature | Status | Details |
|---------|--------|---------|
| **Keyboard Sharing** | ✅ Core | Full keyboard input capture and injection |
| **Clipboard Sync** | ✅ Core | Text clipboard synchronization (bidirectional) |
| **Mac → Windows Control** | ✅ Primary | macOS controlling Windows with key mapping |
| **Peer-to-Peer Mode** | ✅ Core | No master-slave architecture |
| **IP-Based Device ID** | ✅ Core | Device identification and naming |
| **Semantic Input Mapping** | ✅ Core | Unified input semantics (e.g., COPY, PASTE) |
| **Web UI** | ✅ Basic | Device list, naming, target selection, status |
| **Configurable Mappings** | ✅ Core | User-defined input → semantic → target mapping |

### ❌ Explicitly Out of Scope (MVP)

- Mouse/pointer control
- File transfer
- Screen sharing
- Public internet connectivity (requires Tailscale)

### 📅 Phase 2+ (Future)

- Full bidirectional control (Windows ↔ macOS ↔ Linux)
- Advanced gesture support
- Custom macro recording
- Mobile device support
- Cloud sync for configurations

---

## System Architecture

### High-Level Overview

```
┌─────────────────────────────────────────────┐
│         OmniLink (Each Device)              │
├─────────────────────────────────────────────┤
│                                             │
│  ┌──────────────┐      ┌────────────────┐  │
│  │ Input Layer  │      │ Web UI Server  │  │
│  │ - Keyboard   │      │ - Device List  │  │
│  │ - Clipboard  │      │ - Config Mgmt  │  │
│  └──────┬───────┘      └────────┬───────┘  │
│         │                       │          │
│  ┌──────▼──────────────────────▼────────┐  │
│  │   Semantic Mapping Engine             │  │
│  │   (Input → Unified Semantics)         │  │
│  └──────┬─────────────────────────────┬──┘  │
│         │                             │    │
│  ┌──────▼──────┐            ┌────────▼──┐  │
│  │ Output Mgmt │            │ Network   │  │
│  │ - Inject    │            │ Handler   │  │
│  │ - OS-Specific          │ (UDP/TCP) │  │
│  └─────────────┘            └──────────┘  │
│         │                         │       │
└─────────┼─────────────────────────┼───────┘
          │                         │
          ▼ (injected locally)      ▼ (LAN/Tailscale)
      [Local OS]              [Network → Other Devices]
```

### Process Model

Each device runs a **unified OmniLink service** with:

1. **Input Capture Layer**
   - Global keyboard hook (OS-specific)
   - Clipboard listener

2. **Semantic Mapping Engine**
   - Converts raw inputs to device-agnostic semantics
   - TOML-based mapping rules (compiled to HashMap for O(1) lookup)
   - Lightweight in-memory cache (only active mapping rules)
   - Example: `[Mac Command + C] → COPY → [Windows Ctrl + C]`

3. **Network Handler**
   - User-configured device IPs (manual + Tailscale support)
   - UDP-based binary protocol (MessagePack/Bincode serialization)
   - Reliable event delivery with minimal latency (<20ms target)

4. **Output Injector**
   - Platform-specific input injection
   - Executes mapped commands on target OS

5. **Web UI Server**
   - Zero-dependency static HTML/CSS/JavaScript
   - No Node.js required (embeds static files in binary)
   - Device management, mapping configuration, **recovery interface**
   - Graceful state recovery on restart

---

## Requirements

### Hardware

- **macOS**: 10.14+ (Intel or Apple Silicon)
- **Windows**: Windows 10/11
- **Linux**: Ubuntu 20.04+ (x11 or Wayland)
- **Network**: LAN or Tailscale VPN connectivity

### Software

**Build Requirements:**
- Rust 1.70+ ([install](https://rustup.rs/))
- Cargo (included with Rust)
- OS-specific dev tools:
  - **macOS**: Xcode Command Line Tools (`xcode-select --install`)
  - **Windows**: Visual Studio Build Tools or MinGW
  - **Linux**: `build-essential`, `libx11-dev`, `libxtst-dev`

**Runtime Requirements:**

- Sufficient permissions for input injection
  - **macOS**: Accessibility permissions
  - **Windows**: Run as Administrator (for input injection)
  - **Linux**: X11 or Wayland with input permissions

---

## Quick Start

### 1. Clone and Build

```bash
# Clone repository
git clone <repository-url>
cd OmniLink

# Build the project
cargo build --release

# Binary location
# - macOS/Linux: ./target/release/omnilink
# - Windows: .\target\release\omnilink.exe
```

### 2. Grant Permissions

#### macOS
```bash
# The app will prompt for Accessibility permission on first run
# Go to System Preferences → Security & Privacy → Accessibility
# Add OmniLink to the allowed apps list
```

#### Windows
```bash
# Run the application with Administrator privileges
# (Right-click → Run as administrator)
```

#### Linux
```bash
# Ensure your user has input permissions (for X11)
sudo usermod -a -G input $USER
# Logout and login for changes to take effect
```

### 3. Configure Peer Devices

Edit `~/.omnilink/peers.toml` to add remote devices:

```toml
# Manual IP configuration (LAN)
[[peer]]
name = "Windows-PC"
ip = "192.168.1.20"
port = 6379

# Tailscale IP configuration
[[peer]]
name = "Ubuntu-Laptop"
ip = "100.64.1.5"  # Tailscale IP
port = 6379
```

### 4. Start OmniLink

```bash
# Start the service
./omnilink --name "MacBook" --listen 0.0.0.0:6379

# Service will:
# - Load peer configuration
# - Bind input capture hooks
# - Start Web UI on http://localhost:8080
# - Begin listening for remote inputs
```

### 5. Access Web UI

- Open browser: `http://localhost:8080`
- Configure peers, select target device, and start typing
- **Important**: If anything breaks, use **"Reset to Defaults"** button in UI

---

## Usage Guide

### Basic Workflow

1. **Configure Peer IPs**
   - Edit `~/.omnilink/peers.toml` on each device
   - Add all other devices' IPs (LAN or Tailscale)
   - No auto-discovery needed

2. **Start OmniLink on all devices**
   - Each device runs the same binary
   - All services listen on port 6379 (configurable)

3. **Open Web UI** (`http://localhost:8080`)
   ```
   Configured Peers:
   ✓ Windows-PC (192.168.1.20)
   ✓ Ubuntu-Laptop (100.64.1.5)
   ```

4. **Select Target Device**
   - Click the device you want to control
   - All keyboard input goes to that device
   - Current selection is highlighted

5. **Use Keyboard & Clipboard**
   - Type normally → Input automatically mapped and sent
   - Copy on Device A → Automatically available on Device B
   - Works bidirectionally

6. **If Anything Breaks**
   - Click **"Reset to Defaults"** button in Web UI
   - Clears all state, restores original mappings
   - Service continues running without restart

### Keyboard Input Flow

```
You Type on MacBook
       ↓
[Semantic Mapper: Cmd+C → COPY]
       ↓
Sends to Windows-PC
       ↓
[Output Layer: COPY → Ctrl+C]
       ↓
Windows executes Ctrl+C
```

### Example: Copy-Paste Across Devices

**On macOS:**
```
1. Select text
2. Cmd+C (copy)
   → Mapped to COPY semantic
3. Switch to Windows-PC in UI
4. Cmd+V (paste) 
   → Mapped to PASTE semantic
   → Becomes Ctrl+V on Windows
5. Windows receives Ctrl+V
6. Text is pasted ✓
```

---

## Configuration

### Device Configuration

Edit `~/.omnilink/config.toml`:

```toml
[device]
name = "MacBook"
id = "device-uuid-here"

[network]
# Bind address for input server
listen = "0.0.0.0:6379"
# Web UI port
web_ui_port = 8080
```

### Peer Devices Configuration

Edit `~/.omnilink/peers.toml`:

```toml
# Each device you want to control (or be controlled by)
[[peer]]
name = "Windows-PC"
ip = "192.168.1.20"        # LAN or Tailscale IP
port = 6379

[[peer]]
name = "Ubuntu-Laptop"
ip = "100.64.1.5"          # Tailscale VPN IP
port = 6379
```

**Note**: No auto-discovery. You explicitly configure which devices to connect to.

### Key Mapping Configuration

Edit `~/.omnilink/mappings.toml`:

```toml
# Mac to Windows mappings (compiled to HashMap at startup)
[[mapping]]
source_os = "macos"
source_keys = ["cmd", "c"]
semantic = "COPY"
target_os = "windows"
target_keys = ["ctrl", "c"]

[[mapping]]
source_os = "macos"
source_keys = ["cmd", "v"]
semantic = "PASTE"
target_os = "windows"
target_keys = ["ctrl", "v"]

# Pass-through for regular characters (only loaded when needed)
[[mapping]]
source_os = "macos"
source_keys = ["a"]
semantic = "TYPE_A"
target_os = "windows"
target_keys = ["a"]
```

**Performance Note**: Mappings are compiled to in-memory HashMap (O(1) lookup). Only actively used mappings are cached.

### Recovery & Reset

**Web UI Recovery Button**:
- Accessible from any device's Web UI at `http://localhost:8080`
- **"Reset to Defaults"** button:
  - Clears corrupted mappings
  - Resets peer configuration to empty
  - Restores device name to default
  - Service stays running (no restart needed)
  - Configuration files backed up to `.backup` directory

**Manual Recovery** (if Web UI unavailable):
```bash
# Remove all configuration (will use defaults on next start)
rm -rf ~/.omnilink/

# Service will auto-create default config on startup
./omnilink --name "MyDevice"
```

### Platform-Specific Key Names

```
Modifiers:  cmd, ctrl, shift, alt, option
Functions:  enter, backspace, delete, tab, space
Navigation: up, down, left, right, home, end, pageup, pagedown
Editing:    cut, copy, paste, undo, redo
Media:      play, pause, next, prev, volumeup, volumedown
```

---

## Development

### Project Structure

```
OmniLink/
├── src/
│   ├── main.rs                 # Entry point
│   ├── lib.rs                  # Public API
│   ├── input/
│   │   ├── capture.rs          # Input capture layer (OS-specific)
│   │   ├── inject.rs           # Input injection (OS-specific)
│   │   └── mod.rs
│   ├── semantic/
│   │   ├── mapper.rs           # Semantic mapping engine (TOML → HashMap)
│   │   ├── loader.rs           # Config loader
│   │   └── mod.rs
│   ├── network/
│   │   ├── handler.rs          # UDP binary protocol (MessagePack)
│   │   ├── protocol.rs         # Message serialization
│   │   └── mod.rs
│   ├── clipboard/
│   │   ├── monitor.rs          # Clipboard listener
│   │   └── mod.rs
│   ├── web_ui/
│   │   ├── server.rs           # Zero-dependency web server (Axum)
│   │   ├── handlers.rs         # HTTP handlers + recovery logic
│   │   ├── static_files.rs     # Embedded static assets
│   │   └── assets/
│   │       ├── index.html      # Pure HTML/CSS/JS (no framework)
│   │       ├── style.css
│   │       ├── app.js
│   │       └── recovery.js     # Reset to defaults logic
│   └── utils/
│       ├── config.rs
│       ├── recovery.rs         # State recovery utilities
│       └── logging.rs
├── Cargo.toml
├── Cargo.lock
└── README.md
```

### Key Dependencies

```toml
# Core async runtime
tokio = { version = "1", features = ["full"] }

# Configuration & serialization (minimal)
serde = { version = "1", features = ["derive"] }
toml = "0.8"
message-pack = "1.1"  # Binary protocol for network

# Input handling (platform-specific)
# - macOS: cocoa, objc, core-graphics
# - Windows: winapi, inputbot
# - Linux: x11-clipboard, x11-rs

# UDP networking
tokio-util = "0.7"
bytes = "1"

# Lightweight web server (pure HTML, no Node.js)
axum = "0.7"
tower = "0.4"
rust-embed = "8"  # Embed static files in binary
```

**Zero Node.js dependencies**: Static assets (HTML/CSS/JS) are embedded in the binary at compile time.

### Building for Specific Platform

```bash
# macOS (both Intel and Apple Silicon)
cargo build --release --target x86_64-apple-darwin
cargo build --release --target aarch64-apple-darwin

# Windows (64-bit)
cargo build --release --target x86_64-pc-windows-msvc

# Linux
cargo build --release --target x86_64-unknown-linux-gnu
```

### Testing

```bash
# Run all tests
cargo test

# Run with logging
RUST_LOG=debug cargo test -- --nocapture

# Integration tests
cargo test --test '*' -- --nocapture
```

---

## Roadmap

### Phase 1: MVP (Current)
- [x] Project structure
- [ ] macOS input capture
- [ ] Windows input injection
- [ ] Basic semantic mapper
- [ ] Network communication (UDP)
- [ ] Device discovery
- [ ] Simple web UI
- [ ] Clipboard sync
- [ ] Mac → Windows control flow

### Phase 2: Full Peer-to-Peer
- [ ] Windows → macOS control
- [ ] Linux support
- [ ] Bidirectional mappings
- [ ] Configuration UI enhancements
- [ ] Persistent device list

### Phase 3: Advanced Features
- [ ] Custom macro recording
- [ ] Gesture support
- [ ] Performance optimization
- [ ] Cloud config sync
- [ ] Mobile device support

---

## Troubleshooting

### Keyboard inputs not working
1. Check permissions (macOS Accessibility, Windows Admin)
2. Verify network connectivity: `ping <target-device-ip>`
3. Check logs: `RUST_LOG=debug ./omnilink`

### Devices not discovering each other
1. Ensure both on same network (or Tailscale connected)
2. Check firewall: Port 6379 should be open
3. Try manual IP entry if broadcast fails

### Clipboard sync not working
1. Verify clipboard monitor is running
2. Check for permission issues
3. Only text is supported in MVP (no images)

---

## Support

- 📖 [Documentation](docs/)
- 🐛 [Issue Tracker](issues)
- 💬 [Discussions](discussions)

---

**Happy cross-device controlling! 🚀**
