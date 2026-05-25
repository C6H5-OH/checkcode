# CheckCode - 验证码多平台自动填充工具

手机收到验证码，电脑自动填入。全程无需碰手机。

## 工作原理

```
┌──────────────┐     E2E加密      ┌──────────────┐     E2E加密      ┌───────────────────────┐
│  Android App  │ ──────────────▶ │  Cloud Relay  │ ──────────────▶ │  Desktop App (Tauri)   │
│  短信无感监听  │    WebSocket    │  只转发密文    │    WebSocket    │  ├─ 系统通知 + 剪贴板   │
│  验证码提取    │                 │              │                 │  └─ Browser Extension  │
└──────────────┘                 └──────────────┘                 └───────────────────────┘
```

1. Android 手机监听短信，自动提取验证码
2. 验证码端到端加密后通过 Cloud Relay 转发（服务器无法读取）
3. 桌面端接收解密，自动复制到剪贴板 + 弹出通知
4. 浏览器扩展自动识别验证码输入框并填入

## 支持平台

| 组件 | 平台 |
|------|------|
| 手机端 | Android 8.0+（侧载安装） |
| 桌面端 | Windows 10 (1803+)、Ubuntu 20.04 |
| 服务端 | Ubuntu Server 22.04 LTS / Docker |
| 浏览器扩展 | Chrome / Edge (MV3)、Firefox |

## 快速开始

### 1. 部署 Cloud Relay Server

**Docker（推荐）：**
```bash
docker build -t checkcode-relay ./server
docker run -d -p 8080:8080 -e RELAY_ADDR=0.0.0.0:8080 checkcode-relay
```

**从源码构建：**
```bash
cd server
cargo build --release
RELAY_ADDR=0.0.0.0:8080 ./target/release/checkcode-relay
```

### 2. 安装 Desktop App

```bash
cd desktop
npm install
npm run tauri dev      # 开发模式
npm run tauri build    # 生产构建
```

### 3. 安装 Android App

```bash
cd android
./gradlew assembleDebug          # 构建 debug APK
./gradlew installDebug           # 安装到手机
```

或直接从 Releases 下载 APK 侧载安装。

### 4. 安装浏览器扩展

1. 打开 Chrome/Edge，进入 `chrome://extensions/`
2. 开启「开发者模式」
3. 点击「加载已解压的扩展程序」，选择 `extension/` 目录

### 5. 配对

1. 打开桌面端，记下显示的 6 位配对码
2. 手机端输入配对码，完成配对
3. 发送测试短信，验证桌面端是否收到

## 项目结构

```
share_checkcode/
├── android/                  # Android App
│   └── app/src/main/java/
│       └── com/checkcode/app/
│           ├── sms/           # 短信监听 + 验证码提取
│           ├── relay/         # WebSocket 客户端
│           └── ui/            # Jetpack Compose 界面
├── desktop/                  # Tauri 桌面应用
│   ├── src-tauri/src/
│   │   ├── relay.rs          # Cloud Relay 客户端
│   │   └── ext_bridge.rs     # 浏览器扩展通信桥
│   └── src/                  # React 前端
├── extension/                # 浏览器扩展
│   ├── content.js            # 页面输入框检测 + 自动填充
│   └── background.js         # 与 Tauri 本地 bridge 通信
└── server/                   # Cloud Relay 服务
    └── src/
        ├── protocol.rs       # 消息协议定义
        └── relay.rs          # WebSocket relay 核心
```

## 通信协议

客户端与服务端通过 WebSocket 交换 JSON 消息：

| 方向 | 消息类型 | 说明 |
|------|----------|------|
| → Server | `register` | 设备注册，携带 device_id 和 device_type |
| → Server | `pair` | 配对请求，携带 pairing_code |
| → Server | `code` | 发送验证码，携带 target_device 和 encrypted_payload |
| → Server | `ping` | 心跳 |
| ← Server | `registered` | 注册成功，返回 device_id |
| ← Server | `paired` | 配对成功，返回 partner_device |
| ← Server | `code` | 接收验证码，携带 from_device 和 encrypted_payload |
| ← Server | `pong` | 心跳回复 |
| ← Server | `error` | 错误信息 |

加密载荷格式（Phase 2 实现）：
```json
{ "nonce": "<base64>", "ciphertext": "<base64>" }
```

## 安全设计

- **端到端加密**：验证码在手机端加密后才发送，Cloud Relay 只转发密文，无法读取内容
- **X25519 密钥交换**：配对时通过 6 位配对码保护公钥交换过程
- **AES-256-GCM**：每条消息使用随机 nonce 加密，防止重放攻击
- **密钥安全存储**：Android Keystore / Windows DPAPI / Linux Secret Service
- **消息即转即弃**：Cloud Relay 不存储任何消息内容

## 验证码识别

支持以下格式的自动提取：

| 格式 | 示例 |
|------|------|
| 中文验证码 | `验证码: 123456`、`验证码为123456` |
| 英文验证码 | `Your verification code is 123456` |
| OTP | `OTP: 123456` |
| PIN | `PIN: 123456` |
| 通用 | `code: 123456` |

支持自定义正则规则（Phase 4）。

## 开发路线

| 阶段 | 目标 | 状态 |
|------|------|------|
| Phase 1 | MVP：端到端跑通验证码传递（无加密） | ✅ 完成 |
| Phase 2 | E2E 加密 + 配对机制 | 📋 计划中 |
| Phase 3 | 浏览器扩展自动填充 | ✅ 基础完成 |
| Phase 4 | 体验打磨：多设备、自定义规则、UI | 📋 计划中 |

## 许可证

MIT
