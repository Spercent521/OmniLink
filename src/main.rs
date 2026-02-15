use omnilink::{AppState, Device, KeyboardEvent, ModifierFlags, KeyEventType, OperatingSystem, init_logging};

#[tokio::main]
async fn main() {
    init_logging();
    
    println!("╔═══════════════════════════════════════════════════════════╗");
    println!("║   🔗 OmniLink - Peer-to-Peer Input Sharing Demo          ║");
    println!("╚═══════════════════════════════════════════════════════════╝\n");

    demo_device_management();
    demo_keyboard_events();
    demo_type_system();
    
    println!("\n╔═══════════════════════════════════════════════════════════╗");
    println!("║   📊 当前功能状态总结                                     ║");
    println!("╚═══════════════════════════════════════════════════════════╝");
    println!("✅ 已实现:");
    println!("  • Rust 项目结构和构建系统");
    println!("  • 设备管理 (Device, AppState)");
    println!("  • 类型系统 (KeyboardEvent, ModifierFlags, OS枚举)");
    println!("  • 错误处理 (OmniLinkError)");
    println!("  • 日志系统 (tracing)");
    println!("  • 异步运行时 (Tokio)");
    
    println!("\n⏸️  待集成 (代码已写好，暂时禁用):");
    println!("  • 配置文件管理 (TOML)");
    println!("  • 语义映射引擎 (Cmd↔Ctrl转换)");
    println!("  • UDP 网络通信 (MessagePack)");
    println!("  • Web 管理界面 (HTML/CSS/JS)");
    println!("  • 输入捕获/注入 (OS hooks)");
    println!("  • 剪贴板同步");
    
    println!("\n🚀 下一步: 逐个恢复模块，参见 NEXT_STEPS.md");
    println!("\n按 Ctrl+C 退出...");

    // Keep running
    loop {
        tokio::time::sleep(tokio::time::Duration::from_secs(10)).await;
    }
}

fn demo_device_management() {
    println!("\n📱 演示 1: 设备管理");
    println!("─────────────────────────────────────────────────────────────");
    
    // Create local device
    let device = Device::new(
        "MacBook-Pro".to_string(),
        "192.168.1.100".to_string(),
        6379,
    );
    println!("✓ 创建本地设备:");
    println!("  ID:   {}", device.id);
    println!("  名称: {}", device.name);
    println!("  地址: {}", device.socket_addr());

    // Create app state and add peers
    let mut app_state = AppState::new(device);
    
    let peer1 = Device::new(
        "Windows-PC".to_string(),
        "192.168.1.101".to_string(),
        6379,
    );
    let peer1_id = peer1.id.clone();
    app_state.add_peer(peer1);
    
    let peer2 = Device::new(
        "Linux-Laptop".to_string(),
        "192.168.1.102".to_string(),
        6379,
    );
    app_state.add_peer(peer2);
    
    println!("\n✓ 添加对等设备: {} 台", app_state.peers.len());
    for (id, peer) in &app_state.peers {
        println!("  • {} ({}) - {}", peer.name, id[..8].to_string(), peer.socket_addr());
    }
    
    // Set target
    app_state.set_target(peer1_id);
    if let Some(target) = app_state.current_target() {
        println!("\n✓ 当前控制目标: {} ({})", target.name, target.ip);
    }
}

fn demo_keyboard_events() {
    println!("\n\n⌨️  演示 2: 键盘事件处理");
    println!("─────────────────────────────────────────────────────────────");
    
    // Create keyboard events
    let event1 = KeyboardEvent {
        key: "c".to_string(),
        modifiers: ModifierFlags {
            ctrl: false,
            alt: false,
            shift: false,
            meta: true,  // Cmd on macOS
        },
        event_type: KeyEventType::KeyDown,
    };
    
    println!("✓ macOS 复制快捷键:");
    println!("  按键: {}", event1.key);
    println!("  修饰键: Cmd={}, Ctrl={}, Alt={}, Shift={}", 
        event1.modifiers.meta, event1.modifiers.ctrl, 
        event1.modifiers.alt, event1.modifiers.shift);
    println!("  事件类型: {:?}", event1.event_type);
    
    let event2 = KeyboardEvent {
        key: "v".to_string(),
        modifiers: ModifierFlags {
            ctrl: true,
            alt: false,
            shift: false,
            meta: false,
        },
        event_type: KeyEventType::KeyDown,
    };
    
    println!("\n✓ Windows 粘贴快捷键:");
    println!("  按键: {}", event2.key);
    println!("  修饰键: Cmd={}, Ctrl={}, Alt={}, Shift={}", 
        event2.modifiers.meta, event2.modifiers.ctrl, 
        event2.modifiers.alt, event2.modifiers.shift);
    
    println!("\n💡 语义映射引擎可以将 Cmd+C (macOS) 转换为 Ctrl+C (Windows)");
}

fn demo_type_system() {
    println!("\n\n🏗️  演示 3: 类型系统");
    println!("─────────────────────────────────────────────────────────────");
    
    println!("✓ 支持的操作系统:");
    let os_list = vec![
        OperatingSystem::MacOS,
        OperatingSystem::Windows,
        OperatingSystem::Linux,
    ];
    
    for os in os_list {
        println!("  • {:?}", os);
    }
    
    println!("\n✓ 核心数据结构:");
    println!("  • Device          - 设备信息 (ID, 名称, IP, 端口)");
    println!("  • AppState        - 应用状态 (本地设备, 对等列表, 目标)");
    println!("  • KeyboardEvent   - 键盘事件 (按键, 修饰键, 类型)");
    println!("  • ModifierFlags   - 修饰键标志位");
    println!("  • InputEvent      - 输入事件枚举 (键盘/鼠标)");
    println!("  • OperatingSystem - 操作系统枚举");
    println!("  • OmniLinkError   - 统一错误类型");
}
