#!/usr/bin/env python3
"""
MacBook Air 键盘发送端
将键盘输入通过UDP发送到Windows
"""

from pynput import keyboard
import socket
import json
import sys

# ===== 配置区 =====
WINDOWS_IP = "192.168.1.100"  # 修改为你的Windows IP地址
PORT = 6379
# ==================

sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)

# 键盘映射 - macOS特殊键到通用名称
KEY_MAPPING = {
    keyboard.Key.cmd: "win",  # Command → Windows键
    keyboard.Key.cmd_r: "win",
    keyboard.Key.ctrl: "ctrl",
    keyboard.Key.ctrl_l: "ctrl",
    keyboard.Key.ctrl_r: "ctrl",
    keyboard.Key.shift: "shift",
    keyboard.Key.shift_l: "shift",
    keyboard.Key.shift_r: "shift",
    keyboard.Key.alt: "alt",
    keyboard.Key.alt_l: "alt",
    keyboard.Key.alt_r: "alt",
    keyboard.Key.space: "space",
    keyboard.Key.enter: "enter",
    keyboard.Key.backspace: "backspace",
    keyboard.Key.tab: "tab",
    keyboard.Key.esc: "esc",
    keyboard.Key.delete: "delete",
    keyboard.Key.up: "up",
    keyboard.Key.down: "down",
    keyboard.Key.left: "left",
    keyboard.Key.right: "right",
}

def send_key(action, key):
    """发送键盘事件到Windows"""
    try:
        # 处理普通字符键
        if hasattr(key, 'char') and key.char is not None:
            key_name = key.char
        # 处理特殊键
        elif key in KEY_MAPPING:
            key_name = KEY_MAPPING[key]
        else:
            key_name = str(key).replace('Key.', '')
        
        # 构造数据包
        data = json.dumps({
            "action": action,  # "press" 或 "release"
            "key": key_name
        })
        
        # 发送UDP包
        sock.sendto(data.encode('utf-8'), (WINDOWS_IP, PORT))
        print(f"→ {action:7s} {key_name}")
        
    except Exception as e:
        print(f"✗ Error: {e}")

def on_press(key):
    """按键按下事件"""
    send_key("press", key)

def on_release(key):
    """按键释放事件"""
    send_key("release", key)
    
    # 按ESC三次退出
    if key == keyboard.Key.esc:
        print("\n✓ ESC pressed, exiting...")
        return False

def main():
    print("=" * 60)
    print("MacBook Air 键盘发送端")
    print("=" * 60)
    print(f"目标地址: {WINDOWS_IP}:{PORT}")
    print("按 ESC 退出")
    print("=" * 60)
    print()
    
    # 测试连接
    try:
        test_data = json.dumps({"action": "test", "key": "connection"})
        sock.sendto(test_data.encode('utf-8'), (WINDOWS_IP, PORT))
        print("✓ 连接测试发送成功")
    except Exception as e:
        print(f"✗ 连接测试失败: {e}")
        print(f"请确保Windows端已启动并监听 {PORT} 端口")
        sys.exit(1)
    
    print("\n开始监听键盘...\n")
    
    # 启动键盘监听
    with keyboard.Listener(
        on_press=on_press,
        on_release=on_release
    ) as listener:
        listener.join()
    
    print("\n✓ 程序已退出")

if __name__ == "__main__":
    # 检查配置
    if WINDOWS_IP == "192.168.1.100":
        print("\n⚠️  警告: 请修改脚本中的 WINDOWS_IP 为你的Windows实际IP地址\n")
        response = input("是否继续使用默认IP? (y/N): ")
        if response.lower() != 'y':
            sys.exit(0)
    
    try:
        main()
    except KeyboardInterrupt:
        print("\n\n✓ 用户中断，程序退出")
    except Exception as e:
        print(f"\n✗ 错误: {e}")
        import traceback
        traceback.print_exc()
