# TOTP 2FA API (Rust)

使用 Rust + Actix-Web 实现的 TOTP 两步验证码生成器 API。

## ✨ 功能

- **REST API** - 提供 GET/POST 接口生成 TOTP 验证码
- **Web 界面** - 内置两个 Web 前端
  - `/` - 本地计算版（纯前端，Secret 不发送到服务器）
  - `/api` - API 调用版
- **高性能** - Rust 实现，编译后单文件部署
- **轻量级** - 无外部依赖，启动即用

## 🚀 快速开始

### 编译

```bash
cargo build --release
```

### 运行

```bash
./target/release/totp-api
# 服务运行在 http://localhost:8000
```

## 📡 API 文档

### GET /totp/{secret}

获取指定 Secret 的 TOTP 验证码。

```bash
curl http://localhost:8000/totp/JBSWY3DPEHPK3PXP
```

响应:
```json
{
  "code": "123456",
  "remaining_seconds": 15
}
```

### POST /totp

通过 JSON Body 获取验证码。

```bash
curl -X POST http://localhost:8000/totp \
  -H "Content-Type: application/json" \
  -d '{"secret": "JBSWY3DPEHPK3PXP"}'
```

## 📁 项目结构

```
2fa-api-rust/
├── Cargo.toml          # Rust 项目配置
├── src/
│   └── main.rs         # 主程序
├── static/
│   ├── index.html      # 本地计算版 Web 界面
│   └── index-api.html  # API 调用版 Web 界面
└── README.md
```

## 🔧 技术栈

- **Actix-Web** - 高性能 Web 框架
- **HMAC-SHA1** - TOTP 算法实现
- **Base32** - Secret 解码

## 📜 License

MIT
