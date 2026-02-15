#!/usr/bin/env python
"""
Windows 键盘接收端
接收来自MacBook的键盘事件并注入到Windows
"""

import socket
import json
import pyautogui
import sys

# ===== 配置区 =====
PORT = 6379
# ==================

# 配置pyautogui
pyautogui.FAILSAFE = False  # 禁用安全模式
pyautogui.PAUSE = 0.001     # 最小延迟

# 键名映射 - 确保与Windows兼容
KEY_MAPPING = {
    "win": "win",
    "ctrl": "ctrl",
    "shift": "shift",
    "alt": "alt",
    "space": "space",
    "enter": "enter",
    "backspace": "backspace",
    "tab": "tab",
    "esc": "esc",
    "delete": "delete",
    "up": "up",
    "down": "down",
    "left": "left",
    "right": "right",
}

def inject_key(action, key):
    """注入键盘事件到Windows"""
    try:
        # 映射键名
        mapped_key = KEY_MAPPING.get(key, key)
        
        if action == "press":
            pyautogui.keyDown(mapped_key)
            print(f"← press   {mapped_key}")
        elif action == "release":
            pyautogui.keyUp(mapped_key)
            print(f"← release {mapped_key}")
        
    except Exception as e:
        print(f"✗ 注入失败 {key}: {e}")

def main():
    print("=" * 60)
    print("Windows 键盘接收端")
    print("=" * 60)
    print(f"监听端口: {PORT}")
    print("等待来自MacBook的键盘事件...")
    print("=" * 60)
    print()
    
    # 创建UDP socket
    sock = socket.socket(socket.AF_INET, socket.SOCK_DGRAM)
    
    try:
        sock.bind(("0.0.0.0", PORT))
        print(f"✓ 成功绑定端口 {PORT}")
    except Exception as e:
        print(f"✗ 绑定端口失败: {e}")
        print(f"  可能端口 {PORT} 已被占用")
        print(f"  请修改脚本中的 PORT 配置或关闭占用该端口的程序")
        sys.exit(1)
    
    print("\n等待键盘事件...\n")
    
    event_count = 0
    
    # 接收循环
    while True:
        try:
            # 接收UDP数据
            data, addr = sock.recvfrom(1024)
            
            # 解析JSON
            event = json.loads(data.decode('utf-8'))
            action = event.get("action", "")
            key = event.get("key", "")
            
            # 处理测试连接
            if action == "test":
                print(f"✓ 收到来自 {addr[0]} 的连接测试")
                continue
            
            # 注入键盘事件
            if action in ["press", "release"] and key:
                inject_key(action, key)
                event_count += 1
                
                # 每100个事件显示一次统计
                if event_count % 100 == 0:
                    print(f"\n--- 已处理 {event_count} 个事件 ---\n")
            
        except KeyboardInterrupt:
            print("\n\n✓ 用户中断，程序退出")
            break
        except json.JSONDecodeError:
            print(f"✗ 无效的JSON数据")
        except Exception as e:
            print(f"✗ 处理错误: {e}")
            import traceback
            traceback.print_exc()
    
    sock.close()
    print(f"\n✓ 总共处理了 {event_count} 个键盘事件")
    print("✓ 程序已退出")

if __name__ == "__main__":
    # 检查防火墙提示
    print("\n💡 提示:")
    print(f"   1. 确保Windows防火墙允许端口 {PORT}")
    print(f"   2. 如果看不到键盘输入，请检查目标窗口是否获得焦点")
    print(f"   3. 有些程序（如管理员权限程序）可能无法接收注入的输入")
    print()
    
    input("按回车键开始... ")
    print()
    
    try:
        main()
    except Exception as e:
        print(f"\n✗ 错误: {e}")
        import traceback
        traceback.print_exc()
