# 🔗 OmniLink 系统API参考文档

**更新时间**: 2025-02-15  
**用途**: 实现跨平台输入捕获和注入所需的系统API文档

---

## 🍎 macOS API 文档

### 1. CGEvent API (键盘/鼠标捕获和注入)

**官方文档**:
- 📖 [CGEvent Reference (Apple Developer)](https://developer.apple.com/documentation/coregraphics/cgevent)
- 📖 [Quartz Event Services](https://developer.apple.com/documentation/coregraphics/quartz_event_services)
- 📖 [CGEventTap](https://developer.apple.com/documentation/coregraphics/1454426-cgeventtapcreate)

**关键函数**:
```c
// 创建事件监听
CGEventTapCreate(
    CGEventTapLocation tap,
    CGEventTapPlacement place,
    CGEventTapOptions options,
    CGEventMask eventsOfInterest,
    CGEventTapCallBack callback,
    void *userInfo
);

// 创建键盘事件
CGEventCreateKeyboardEvent(CGEventSourceRef source, CGKeyCode virtualKey, bool keyDown);

// 发送事件
CGEventPost(CGEventTapLocation tap, CGEventRef event);
```

**Rust Crate**:
- 📦 [cocoa](https://crates.io/crates/cocoa) - macOS Foundation/AppKit绑定
- 📦 [core-graphics](https://crates.io/crates/core-graphics) - CoreGraphics绑定
- 📦 [objc](https://crates.io/crates/objc) - Objective-C运行时

**示例代码**:
```rust
// Cargo.toml
[target.'cfg(target_os = "macos")'.dependencies]
cocoa = "0.25"
core-graphics = "0.23"
objc = "0.2"

// 使用示例
use core_graphics::event::{CGEvent, CGEventTapLocation, CGEventType};

fn capture_keyboard() {
    // 创建事件tap
    let event_tap = CGEventTap::new(
        CGEventTapLocation::HID,
        CGEventTapPlacement::HeadInsertEventTap,
        CGEventTapOptions::DefaultTap,
        vec![CGEventType::KeyDown, CGEventType::KeyUp],
        |_proxy, _type, event| {
            // 处理事件
            event
        }
    );
}
```

**教程资源**:
- 🎓 [NSEvent and CGEvent in Swift](https://developer.apple.com/forums/tags/cgevent)
- 🎓 [Handling Keyboard Events](https://developer.apple.com/documentation/appkit/nsresponder/1535904-keydown)

---

### 2. NSPasteboard API (剪贴板)

**官方文档**:
- 📖 [NSPasteboard (Apple Developer)](https://developer.apple.com/documentation/appkit/nspasteboard)
- 📖 [Pasteboard Programming Guide](https://developer.apple.com/library/archive/documentation/Cocoa/Conceptual/PasteboardGuide106/Introduction/Introduction.html)

**关键函数**:
```objc
// 获取通用剪贴板
[NSPasteboard generalPasteboard];

// 读取文本
NSString *text = [pasteboard stringForType:NSPasteboardTypeString];

// 写入文本
[pasteboard setString:@"text" forType:NSPasteboardTypeString];
```

**Rust Crate**:
- 📦 [clipboard](https://crates.io/crates/clipboard) - 跨平台剪贴板库
- 📦 [arboard](https://crates.io/crates/arboard) - 更现代的剪贴板库

---

## 🪟 Windows API 文档

### 1. Windows Hook API (键盘捕获)

**官方文档**:
- 📖 [SetWindowsHookEx (Microsoft Docs)](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-setwindowshookexa)
- 📖 [Hooks Overview](https://learn.microsoft.com/en-us/windows/win32/winmsg/hooks)
- 📖 [WH_KEYBOARD_LL](https://learn.microsoft.com/en-us/windows/win32/winmsg/lowlevelkeyboardproc)

**关键函数**:
```cpp
// 安装低级键盘钩子
HHOOK SetWindowsHookEx(
    int idHook,          // WH_KEYBOARD_LL
    HOOKPROC lpfn,       // 回调函数
    HINSTANCE hmod,      // DLL句柄
    DWORD dwThreadId     // 0表示全局
);

// 回调函数
LRESULT CALLBACK LowLevelKeyboardProc(
    int nCode,
    WPARAM wParam,       // WM_KEYDOWN, WM_KEYUP等
    LPARAM lParam        // KBDLLHOOKSTRUCT指针
);
```

**Rust Crate**:
- 📦 [winapi](https://crates.io/crates/winapi) - Windows API绑定
- 📦 [windows](https://crates.io/crates/windows) - 官方Windows Rust绑定
- 📦 [inputbot](https://crates.io/crates/inputbot) - 高级输入库

**示例代码**:
```rust
// Cargo.toml
[target.'cfg(target_os = "windows")'.dependencies]
winapi = { version = "0.3", features = ["winuser", "processthreadsapi"] }

// 使用示例
use winapi::um::winuser::{SetWindowsHookExA, WH_KEYBOARD_LL, KBDLLHOOKSTRUCT};

unsafe extern "system" fn keyboard_hook(
    code: i32,
    wparam: usize,
    lparam: isize,
) -> isize {
    if code >= 0 {
        let kb = *(lparam as *const KBDLLHOOKSTRUCT);
        println!("Key code: {}", kb.vkCode);
    }
    CallNextHookEx(null_mut(), code, wparam, lparam)
}

fn install_hook() {
    unsafe {
        SetWindowsHookExA(
            WH_KEYBOARD_LL,
            Some(keyboard_hook),
            null_mut(),
            0
        );
    }
}
```

---

### 2. SendInput API (键盘注入)

**官方文档**:
- 📖 [SendInput Function](https://learn.microsoft.com/en-us/windows/win32/api/winuser/nf-winuser-sendinput)
- 📖 [INPUT Structure](https://learn.microsoft.com/en-us/windows/win32/api/winuser/ns-winuser-input)
- 📖 [Virtual-Key Codes](https://learn.microsoft.com/en-us/windows/win32/inputdev/virtual-key-codes)

**关键函数**:
```cpp
UINT SendInput(
    UINT cInputs,        // 输入事件数量
    LPINPUT pInputs,     // INPUT结构数组
    int cbSize           // INPUT结构大小
);

// INPUT结构
typedef struct tagINPUT {
    DWORD type;          // INPUT_KEYBOARD
    KEYBDINPUT ki;       // 键盘输入
} INPUT;
```

**示例代码**:
```rust
use winapi::um::winuser::{SendInput, INPUT, INPUT_KEYBOARD, KEYBDINPUT};

fn send_key(vk_code: u16) {
    let mut input = INPUT {
        type_: INPUT_KEYBOARD,
        u: unsafe {
            std::mem::transmute(KEYBDINPUT {
                wVk: vk_code,
                wScan: 0,
                dwFlags: 0,
                time: 0,
                dwExtraInfo: 0,
            })
        },
    };
    
    unsafe {
        SendInput(1, &mut input, std::mem::size_of::<INPUT>() as i32);
    }
}
```

---

### 3. Clipboard API (剪贴板)

**官方文档**:
- 📖 [Clipboard Functions](https://learn.microsoft.com/en-us/windows/win32/dataxchg/clipboard-functions)
- 📖 [Using the Clipboard](https://learn.microsoft.com/en-us/windows/win32/dataxchg/using-the-clipboard)

**关键函数**:
```cpp
OpenClipboard(NULL);
EmptyClipboard();
SetClipboardData(CF_TEXT, hData);
CloseClipboard();
```

---

## 🐧 Linux API 文档

### 1. X11 API (键盘捕获)

**官方文档**:
- 📖 [X11 Documentation](https://www.x.org/releases/current/doc/)
- 📖 [Xlib Programming Manual](https://tronche.com/gui/x/xlib/)
- 📖 [XGrabKey](https://tronche.com/gui/x/xlib/input/XGrabKey.html)

**关键函数**:
```c
// 连接X服务器
Display *display = XOpenDisplay(NULL);

// 注册键盘钩子
XGrabKey(display, keycode, modifiers, grab_window, owner_events, 
         pointer_mode, keyboard_mode);

// 处理事件
XNextEvent(display, &event);
```

**Rust Crate**:
- 📦 [x11](https://crates.io/crates/x11) - X11 FFI绑定
- 📦 [x11rb](https://crates.io/crates/x11rb) - 纯Rust X11客户端
- 📦 [evdev](https://crates.io/crates/evdev) - Linux输入设备

**示例代码**:
```rust
// Cargo.toml
[target.'cfg(target_os = "linux")'.dependencies]
x11 = { version = "2.21", features = ["xlib", "xtest"] }

// 使用示例
use x11::xlib::*;

fn capture_keyboard() {
    unsafe {
        let display = XOpenDisplay(std::ptr::null());
        let root = XDefaultRootWindow(display);
        
        // 注册键盘事件
        XSelectInput(display, root, KeyPressMask | KeyReleaseMask);
        
        let mut event: XEvent = std::mem::zeroed();
        loop {
            XNextEvent(display, &mut event);
            // 处理事件
        }
    }
}
```

---

### 2. XTest Extension (键盘注入)

**官方文档**:
- 📖 [XTest Extension](https://www.x.org/releases/X11R7.7/doc/libXtst/xtestlib.html)

**关键函数**:
```c
// 模拟按键
XTestFakeKeyEvent(display, keycode, is_press, delay);
```

---

### 3. evdev (直接设备访问)

**官方文档**:
- 📖 [Linux Input Subsystem](https://www.kernel.org/doc/html/latest/input/input.html)
- 📖 [evdev Documentation](https://www.freedesktop.org/software/libevdev/doc/latest/)

**Rust Crate**:
- 📦 [evdev](https://crates.io/crates/evdev) - evdev设备访问

---

## 📚 通用资源

### Rust跨平台输入库

**现有库** (可以参考):
1. **[enigo](https://crates.io/crates/enigo)** - 跨平台键盘/鼠标控制
   - ⭐ 2.2k stars
   - ✅ 支持macOS/Windows/Linux
   - 📖 [文档](https://docs.rs/enigo/latest/enigo/)

2. **[rdev](https://crates.io/crates/rdev)** - 跨平台输入监听
   - ⭐ 1.4k stars
   - ✅ 全局键盘/鼠标监听
   - 📖 [文档](https://docs.rs/rdev/latest/rdev/)

3. **[inputbot](https://crates.io/crates/inputbot)** - 键盘/鼠标模拟
   - ⭐ 450 stars
   - ✅ Windows/Linux支持
   - 📖 [文档](https://docs.rs/inputbot/latest/inputbot/)

**示例 - 使用enigo注入键盘**:
```rust
use enigo::{Enigo, Key, KeyboardControllable};

let mut enigo = Enigo::new();
enigo.key_down(Key::Control);
enigo.key_click(Key::Layout('c'));
enigo.key_up(Key::Control);
```

**示例 - 使用rdev监听键盘**:
```rust
use rdev::{listen, Event, EventType};

fn callback(event: Event) {
    match event.event_type {
        EventType::KeyPress(key) => {
            println!("Key pressed: {:?}", key);
        }
        _ => ()
    }
}

listen(callback).unwrap();
```

---

### 学习资源

**书籍**:
- 📖 [Programming Rust (2nd Edition)](https://www.oreilly.com/library/view/programming-rust-2nd/9781492052586/) - Rust系统编程
- 📖 [The Rustonomicon](https://doc.rust-lang.org/nomicon/) - Unsafe Rust和FFI

**博客/教程**:
- 🎓 [Rust FFI Omnibus](http://jakegoulding.com/rust-ffi-omnibus/) - FFI示例集合
- 🎓 [Writing a Global Keyboard Hook in Rust](https://www.reddit.com/r/rust/comments/8xq7i9/global_keyboard_hook_in_rust/)
- 🎓 [Cross-platform Input Handling in Rust](https://michael-f-bryan.github.io/rust-ffi-guide/)

**视频**:
- 🎥 [Rust FFI Deep Dive](https://www.youtube.com/results?search_query=rust+ffi+tutorial)
- 🎥 [System Programming with Rust](https://www.youtube.com/results?search_query=rust+system+programming)

---

## 🛠️ 开发工具

### 调试工具

**macOS**:
- `Console.app` - 系统日志查看
- `Instruments` - 性能分析
- `lldb` - 调试器

**Windows**:
- `Spy++` - 窗口消息监视器
- `Process Monitor` - 系统活动监控
- `WinDbg` - 调试器

**Linux**:
- `xev` - X事件监视器
- `evtest` - evdev测试工具
- `gdb` - 调试器

### 测试命令

```bash
# macOS - 测试键盘权限
tccutil reset Accessibility com.yourapp.omnilink

# Linux - 查看输入设备
cat /proc/bus/input/devices

# Linux - 测试键盘事件
sudo evtest /dev/input/event0
```

---

## 🔒 权限要求

### macOS
需要在 **系统偏好设置 > 安全性与隐私 > 辅助功能** 中授权应用

### Windows
需要管理员权限安装全局Hook

### Linux
需要加入 `input` 用户组或root权限：
```bash
sudo usermod -a -G input $USER
```

---

## 💡 快速开始建议

### 方案A: 使用现有库 (推荐新手)
```rust
// 最简单的方案
[dependencies]
enigo = "0.2"  // 键盘注入
rdev = "0.5"   // 键盘监听
arboard = "3"  // 剪贴板
```

**优点**: 
- ✅ 跨平台自动处理
- ✅ 减少90%工作量
- ✅ 经过充分测试

**缺点**:
- ❌ 功能可能不够细粒度
- ❌ 依赖第三方维护

---

### 方案B: 直接使用系统API (推荐高级)
```rust
// 完全控制
[target.'cfg(target_os = "macos")'.dependencies]
core-graphics = "0.23"

[target.'cfg(target_os = "windows")'.dependencies]
winapi = "0.3"

[target.'cfg(target_os = "linux")'.dependencies]
x11 = "2.21"
```

**优点**:
- ✅ 完全控制
- ✅ 最优性能
- ✅ 学习系统编程

**缺点**:
- ❌ 需要深入理解各平台API
- ❌ 开发时间长 (6-9天)
- ❌ 需要处理unsafe代码

---

## 📝 下一步行动

### 1. 快速原型 (1-2天)
使用 `enigo` + `rdev` 快速验证概念

### 2. 深度实现 (1-2周)
逐平台实现系统API调用

### 3. 性能优化 (3-5天)
减少延迟，优化内存占用

---

**相关文件**:
- [BOTTLENECK_ANALYSIS.md](BOTTLENECK_ANALYSIS.md) - 卡点分析
- [NEXT_STEPS.md](NEXT_STEPS.md) - 行动计划
- [TECHNICAL_DESIGN.md](TECHNICAL_DESIGN.md) - 技术设计

---

**最后更新**: 2025-02-15 16:28  
**维护者**: OmniLink Team
