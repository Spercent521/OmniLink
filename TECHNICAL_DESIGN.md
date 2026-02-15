# OmniLink - Technical Design Document

**Status**: MVP Phase 1 | **Updated**: Feb 2026

---

## Table of Contents

1. [Network Protocol](#network-protocol)
2. [Data Structures](#data-structures)
3. [Semantic Mapping Engine](#semantic-mapping-engine)
4. [State Management & Recovery](#state-management--recovery)
5. [API Design](#api-design)
6. [Implementation Roadmap](#implementation-roadmap)

---

## Network Protocol

### Overview

- **Transport**: UDP (connectionless, low-latency)
- **Serialization**: MessagePack (binary, efficient)
- **Port**: 6379 (configurable per device)
- **Reliability**: Simple retry mechanism (max 3 attempts)
- **Latency Target**: <20ms for keyboard events

### Message Format

#### 1. Keyboard Event (Most Common)

```
┌──────────────┬─────────────┬──────────────┬──────────┬──────────────┐
│ Message Type │ Device ID   │ Timestamp    │ Seq      │ Keys + Flags │
│ (1 byte)     │ (16 bytes)  │ (8 bytes)    │ (4 bytes)│ (variable)   │
└──────────────┴─────────────┴──────────────┴──────────┴──────────────┘

Message Type: 0x01
Device ID: SHA1 hash of device name (unique identifier)
Timestamp: Unix timestamp in microseconds (for ordering)
Seq: Sequence number for retry/dup detection
Keys: Array of key codes + modifier flags
```

**Keys Format**:
```
[Modifier Flags (1 byte)][Key Code (2 bytes)] × N

Modifier Flags:
  0b0000_0001 = SHIFT
  0b0000_0010 = CTRL
  0b0000_0100 = ALT
  0b0000_1000 = CMD/WIN
  0b0001_0000 = OPTION (macOS)
  
Key Codes (standardized):
  0x0000-0x007F = ASCII printable
  0xFF00 = Function keys (Return, Backspace, etc.)
```

#### 2. Clipboard Event

```
┌──────────────┬─────────────┬──────────────┬──────────────┐
│ Message Type │ Device ID   │ Timestamp    │ Text Length  │ Text Data
│ (1 byte)     │ (16 bytes)  │ (8 bytes)    │ (4 bytes)    │ (variable)
└──────────────┴─────────────┴──────────────┴──────────────┘

Message Type: 0x02
Text Length: Length of UTF-8 encoded text
Text Data: Raw UTF-8 bytes
```

#### 3. Handshake/Discovery

```
┌──────────────┬─────────────┬──────────────────────┐
│ Message Type │ Device ID   │ Device Name (UTF-8)  │
│ (1 byte)     │ (16 bytes)  │ (variable, max 64)   │
└──────────────┴─────────────┴──────────────────────┘

Message Type: 0x00
Sent periodically (every 30s) or on request
Purpose: Announce presence on the network
```

### Wire Format Example

```
Keyboard Event (Cmd+C on macOS):

Header:     0x01              (keyboard event)
Device ID:  a1b2c3...        (SHA1 of "MacBook")
Timestamp:  1708000000000000  (microseconds)
Seq:        42
Keys:
  - [0b1000_0000, 0x0043]     (CMD + C)
  
Serialized with MessagePack:
[0x01, 0xa1...0xc3, 0xcf..., 0xce..., [[0x80, 0x43]]]
```

### Retry & Acknowledgment

**Simple retry mechanism**:
```
Sender → Receiver (UDP)
  ↓ (no ack received in 5ms)
Sender → Receiver (retry 1)
  ↓ (no ack received in 10ms)
Sender → Receiver (retry 2)
  ↓ (no ack received in 20ms)
Sender → Drop (max retries)
```

**Acknowledgment message** (optional, for reliability):
```
┌──────────────┬─────────────┬──────────┐
│ Message Type │ Device ID   │ Seq      │
│ (1 byte)     │ (16 bytes)  │ (4 bytes)│
└──────────────┴─────────────┴──────────┘

Message Type: 0x03 (ACK)
```

---

## Data Structures

### Core Types (Rust)

```rust
// Device identification
#[derive(Clone, Debug, Hash, Eq, PartialEq)]
pub struct DeviceId(Vec<u8>); // SHA1 hash

pub struct Device {
    pub id: DeviceId,
    pub name: String,
    pub ip: String,
    pub port: u16,
    pub last_seen: SystemTime,
}

// Input event
#[derive(Clone, Debug)]
pub enum InputEvent {
    Keyboard {
        keys: Vec<KeyCode>,
        modifiers: ModifierFlags,
        timestamp: u64,
    },
    Clipboard {
        text: String,
        timestamp: u64,
    },
}

// Key representation
#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum KeyCode {
    Char(char),
    FunctionKey(FunctionKey),
}

#[derive(Clone, Copy, Debug)]
pub struct ModifierFlags {
    pub shift: bool,
    pub ctrl: bool,
    pub alt: bool,
    pub cmd: bool,
    pub option: bool,
}

// Configuration
#[derive(Deserialize)]
pub struct MappingRule {
    pub source_os: OperatingSystem,
    pub source_keys: Vec<String>,  // ["cmd", "c"]
    pub semantic: String,           // "COPY"
    pub target_os: OperatingSystem,
    pub target_keys: Vec<String>,  // ["ctrl", "c"]
}

#[derive(Clone, Copy, Debug, Hash, Eq, PartialEq)]
pub enum OperatingSystem {
    MacOS,
    Windows,
    Linux,
}

// Semantic action
#[derive(Clone, Debug)]
pub enum SemanticAction {
    Copy,
    Paste,
    Cut,
    Undo,
    Redo,
    TypeChar(char),
    ExecuteKeys(Vec<KeyCode>, ModifierFlags),
}
```

### Configuration Files

#### `config.toml`
```toml
[device]
name = "MacBook"                    # Human-readable name
id = "a1b2c3d4e5f6..."             # Auto-generated on first run

[network]
listen = "0.0.0.0:6379"            # Bind address
web_ui_port = 8080                 # Web UI port

[logging]
level = "info"                      # debug, info, warn, error
```

#### `peers.toml`
```toml
[[peer]]
name = "Windows-PC"
ip = "192.168.1.20"
port = 6379

[[peer]]
name = "Ubuntu-Laptop"
ip = "100.64.1.5"
port = 6379
```

#### `mappings.toml`
```toml
# Core platform-specific mappings
[[mapping]]
source_os = "macos"
source_keys = ["cmd", "c"]
semantic = "COPY"
target_os = "windows"
target_keys = ["ctrl", "c"]

[[mapping]]
source_os = "windows"
source_keys = ["ctrl", "c"]
semantic = "COPY"
target_os = "macos"
target_keys = ["cmd", "c"]

# More mappings...
```

---

## Semantic Mapping Engine

### Architecture

```
Raw Input Event
    ↓
Parse Key Combination
    ↓
Look up in HashMap (O(1))
    ↓
Resolve Semantic Action
    ↓
Translate to Target OS Keys
    ↓
Inject into Target Device
```

### Mapping Pipeline

```rust
pub struct SemanticMapper {
    // HashMap for O(1) lookup: (os, keys) → semantic
    mappings: HashMap<(OperatingSystem, Vec<KeyCode>), String>,
    
    // Only load mappings that are actively used
    cache: HashMap<(OperatingSystem, String), Vec<KeyCode>>,
}

impl SemanticMapper {
    pub fn map_input(
        &self,
        event: InputEvent,
        source_os: OperatingSystem,
        target_os: OperatingSystem,
    ) -> Result<OutputEvent> {
        // 1. Parse input
        let keys = self.parse_keys(&event)?;
        
        // 2. Look up semantic
        let semantic = self.mappings
            .get(&(source_os, keys.clone()))
            .ok_or(MappingError::NotFound)?;
        
        // 3. Resolve target keys
        let target_keys = self.resolve_target(semantic, target_os)?;
        
        // 4. Generate output
        Ok(OutputEvent {
            keys: target_keys,
            timestamp: event.timestamp,
        })
    }
    
    fn resolve_target(
        &self,
        semantic: &str,
        target_os: OperatingSystem,
    ) -> Result<Vec<KeyCode>> {
        // Handle semantic → target key translation
        match semantic {
            "COPY" => match target_os {
                OperatingSystem::MacOS => Ok(vec![KeyCode::Cmd, KeyCode::Char('c')]),
                OperatingSystem::Windows => Ok(vec![KeyCode::Ctrl, KeyCode::Char('c')]),
                OperatingSystem::Linux => Ok(vec![KeyCode::Ctrl, KeyCode::Char('c')]),
            },
            _ => Err(MappingError::UnknownSemantic),
        }
    }
}
```

### Performance Optimization

1. **HashMap Caching**: All mappings pre-compiled to HashMap at startup
   - Space: ~50KB for 1000+ mappings
   - Lookup: O(1) constant time

2. **Lazy Resolution**: Target keys resolved only when needed
   - Don't pre-compute all platform translations
   - Only load when `map_input()` is called

3. **Memory Efficiency**:
   - Store only used mappings in cache
   - Re-compute on eviction (LRU cache, optional)
   - Target: <5MB memory overhead

---

## State Management & Recovery

### State Architecture

```
Configuration Layer:
  ├── Device Config (config.toml)
  ├── Peer Configuration (peers.toml)
  └── Mapping Rules (mappings.toml)

Runtime Layer:
  ├── Current Target Device
  ├── Active Mappings Cache
  └── Connection Pool
```

### Recovery Mechanism

#### Scenario 1: Configuration Corruption

```
Problem: User manually edited mappings.toml with syntax errors
Solution:
  1. Detect parse error on startup
  2. Load .backup/mappings.toml if exists
  3. If no backup, use defaults
  4. Log error: "Corrupted mappings.toml, using defaults"
```

#### Scenario 2: Service Crash (Ctrl+C)

```
Problem: OmniLink killed while processing
Solution:
  1. All state is volatile (not persisted during runtime)
  2. On restart, load config files fresh
  3. Selected target device → reset to None
  4. Web UI will show "select target" on first load
```

#### Scenario 3: Web UI "Reset" Button

```
POST /api/reset
  ↓
Handler:
  1. Backup current config to ~/.omnilink/.backup/
  2. Write default mappings.toml
  3. Clear peers.toml
  4. Clear target device selection
  5. Reload all modules
  6. Return 200 OK
  ↓
UI:
  1. Refresh device list
  2. Clear target selection
  3. Show confirmation message
```

### Default Configuration Recovery

```rust
pub struct DefaultConfig;

impl DefaultConfig {
    pub fn device() -> DeviceConfig {
        DeviceConfig {
            name: format!("Device-{}", uuid::Uuid::new_v4()),
            id: DeviceId::generate(),
        }
    }
    
    pub fn mappings() -> Vec<MappingRule> {
        vec![
            // macOS ↔ Windows default mappings
            MappingRule {
                source_os: OperatingSystem::MacOS,
                source_keys: vec!["cmd".into(), "c".into()],
                semantic: "COPY".into(),
                target_os: OperatingSystem::Windows,
                target_keys: vec!["ctrl".into(), "c".into()],
            },
            // ... more mappings
        ]
    }
}
```

### Backup Strategy

```
~/.omnilink/
├── config.toml              (current)
├── peers.toml               (current)
├── mappings.toml            (current)
└── .backup/
    ├── config.toml.1       (timestamp backup)
    ├── peers.toml.1
    ├── mappings.toml.1
    └── recovery_log.txt    (what was recovered)
```

---

## API Design

### HTTP API (Web UI Backend)

#### 1. Get Device Info
```
GET /api/device
Response: {
  "id": "a1b2c3...",
  "name": "MacBook",
  "port": 6379
}
```

#### 2. List Peers
```
GET /api/peers
Response: {
  "peers": [
    {"name": "Windows-PC", "ip": "192.168.1.20", "reachable": true},
    {"name": "Ubuntu-Laptop", "ip": "100.64.1.5", "reachable": false}
  ]
}
```

#### 3. Set Target Device
```
POST /api/target
Body: {"peer_name": "Windows-PC"}
Response: {"current_target": "Windows-PC"}
```

#### 4. Get Current Target
```
GET /api/target
Response: {"current_target": "Windows-PC"}
```

#### 5. Get Mappings
```
GET /api/mappings
Response: {
  "mappings": [
    {
      "id": "map_001",
      "source_os": "macos",
      "source_keys": ["cmd", "c"],
      "semantic": "COPY",
      "target_os": "windows",
      "target_keys": ["ctrl", "c"]
    }
  ]
}
```

#### 6. Add/Update Mapping
```
POST /api/mappings
Body: {
  "source_os": "macos",
  "source_keys": ["cmd", "a"],
  "semantic": "SELECT_ALL",
  "target_os": "windows",
  "target_keys": ["ctrl", "a"]
}
Response: {"id": "map_002", "status": "created"}
```

#### 7. Reset to Defaults
```
POST /api/reset
Body: {} (optional backup flag)
Response: {
  "status": "success",
  "backup_created": true,
  "backup_path": "~/.omnilink/.backup/config-backup-20260215.tar"
}
```

#### 8. Get Logs
```
GET /api/logs?level=error&limit=50
Response: {
  "logs": [
    {
      "timestamp": "2026-02-15T10:30:00Z",
      "level": "error",
      "message": "Failed to connect to Windows-PC"
    }
  ]
}
```

### Internal Modules API

#### InputCapture
```rust
pub trait InputCapture: Send + Sync {
    fn start_listening(&mut self, callback: KeyEventCallback) -> Result<()>;
    fn stop_listening(&mut self) -> Result<()>;
}

type KeyEventCallback = Arc<dyn Fn(KeyEvent) + Send + Sync>;
```

#### InputInject
```rust
pub trait InputInject: Send + Sync {
    fn inject_keys(&self, keys: Vec<KeyCode>, modifiers: ModifierFlags) -> Result<()>;
    fn inject_text(&self, text: &str) -> Result<()>;
}
```

#### NetworkHandler
```rust
pub struct NetworkHandler {
    pub local_port: u16,
}

impl NetworkHandler {
    pub async fn send_event(&self, peer: &Device, event: InputEvent) -> Result<()>;
    pub async fn listen_for_events(&mut self) -> Result<()>;
}
```

---

## Implementation Roadmap

### Phase 1: MVP (Weeks 1-2)

#### Week 1: Core Infrastructure
- [ ] Project setup (Cargo structure)
- [ ] Logging & error handling
- [ ] Configuration loading (TOML parsing)
- [ ] Device identification (UUID generation)

#### Week 1-2: Input Capture & Injection
- [ ] macOS keyboard capture (IOKit)
- [ ] macOS keyboard injection (CGEvent)
- [ ] Windows keyboard capture (GetAsyncKeyState)
- [ ] Windows keyboard injection (SendInput)

#### Week 2: Network & Semantic Mapping
- [ ] UDP handler (send/receive)
- [ ] MessagePack serialization
- [ ] Semantic mapper (TOML → HashMap)
- [ ] Basic mapping rules

#### Week 2: Web UI & Testing
- [ ] Static HTML UI (no framework)
- [ ] HTTP endpoints (Axum)
- [ ] Recovery mechanism
- [ ] Integration tests

### Phase 2: Windows → macOS (Week 3)

- [ ] Bidirectional mapping
- [ ] Reverse key translation
- [ ] Full Windows ↔ macOS support

### Phase 3: Linux & Refinements (Week 4+)

- [ ] Linux input capture (X11)
- [ ] Linux input injection (xdotool)
- [ ] Performance optimization
- [ ] Memory profiling

---

## Key Design Decisions

| Decision | Rationale |
|----------|-----------|
| **UDP over TCP** | Lower latency for keyboard events, acceptable for LAN/VPN |
| **MessagePack** | Binary format, fast, no schema needed |
| **HashMap Mapper** | O(1) lookup for frequently accessed mappings |
| **TOML Config** | Human-readable, easy to edit manually |
| **Embedded HTML UI** | No Node.js dependency, lighter binary |
| **Peer-based (no discovery)** | User controls which devices to connect to |
| **Graceful State Recovery** | No crash can corrupt system, always recoverable |

---

## Performance Targets

| Metric | Target | Notes |
|--------|--------|-------|
| Keyboard latency | <20ms | UDP + efficient serialization |
| Memory usage | <10MB | Minimal caching, on-demand loading |
| Startup time | <2s | Quick config parsing |
| Binary size | <10MB | No frameworks, pure Rust |
| UI response | <100ms | Lightweight HTTP server |

---

**End of Technical Design Document**
