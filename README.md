<p align="center">
  <img src="logo.png" alt="Ruxel Logo" width="180" />
</p>

# Ruxel

安全、高性能的 RESTful API 服务，基于 [Salvo](https://salvo.rs/) 框架构建。

## 功能

- **JWT 认证** — 注册/登录/修改密码/获取当前用户
- **用户管理** — 管理员可增删改查用户（Admin/Viewer 角色）
- **安全防护** — 速率限制、安全响应头、请求体大小限制、CORS 精确控制
- **双数据库** — 同时支持 PostgreSQL 和 MySQL，环境变量一键切换
- **密码安全** — Argon2 哈希存储（等保合规）
- **结构化日志** — JSON 格式输出，便于 SIEM 采集审计

## 快速开始

### 前置要求

- Rust 1.80+
- PostgreSQL 或 MySQL

### 配置

复制 `.env` 文件并修改：

```env
# 数据库（MySQL 示例）
DATABASE_URL=mysql://root:password@localhost:3306/ruxel
DATABASE_TYPE=mysql

# 或 PostgreSQL
# DATABASE_URL=postgres://user:password@localhost:5432/ruxel
# DATABASE_TYPE=postgres

# 服务端口
SERVER_ADDR=0.0.0.0:7878

# JWT 密钥（生产环境请务必修改）
JWT_SECRET=your-production-secret-key
```

### 运行

```bash
cargo run --release
```

启动后自动创建数据库表和默认管理员账户。

### 默认管理员

| 字段 | 值 |
|------|-----|
| 用户名 | `admin` |
| 密码 | `Admin@123456` |

> ⚠️ 请立即登录修改密码！

## API 接口

### 公开接口

| 方法 | 路径 | 说明 |
|------|------|------|
| `GET` | `/` | 欢迎页 |
| `GET` | `/api/v1/health` | 健康检查 |
| `POST` | `/api/v1/auth/register` | 用户注册 |
| `POST` | `/api/v1/auth/login` | 用户登录 |

### 认证接口（需 Bearer Token）

| 方法 | 路径 | 说明 |
|------|------|------|
| `GET` | `/api/v1/auth/me` | 获取当前用户信息 |
| `POST` | `/api/v1/auth/change-password` | 修改密码 |

### 管理员接口（需 Admin 角色）

| 方法 | 路径 | 说明 |
|------|------|------|
| `GET` | `/api/v1/users` | 用户列表 |
| `GET` | `/api/v1/users/{id}` | 获取用户 |
| `PUT` | `/api/v1/users/{id}` | 更新用户 |
| `DELETE` | `/api/v1/users/{id}` | 删除用户 |

## 环境变量

| 变量 | 默认值 | 说明 |
|------|--------|------|
| `DATABASE_URL` | `mysql://root:e71a5abd4e07@localhost:3306/ruxel` | 数据库连接 |
| `DATABASE_TYPE` | `mysql` | 数据库类型（mysql/postgres） |
| `DATABASE_MAX_CONNECTIONS` | `10` | 连接池大小 |
| `SERVER_ADDR` | `0.0.0.0:7878` | 监听地址 |
| `JWT_SECRET` | — | JWT 签名密钥 |
| `JWT_EXPIRATION` | `86400` | Token 过期时间（秒） |
| `RATE_LIMIT_PER_MINUTE` | `120` | 每分钟请求上限 |
| `MAX_BODY_SIZE` | `10485760` | 请求体大小上限（字节） |
| `ALLOWED_ORIGINS` | `http://localhost:3000,http://localhost:5173` | 跨域白名单 |
| `FORCE_HTTPS` | `false` | 是否强制 HTTPS |

## 技术栈

- [Salvo](https://salvo.rs/) — Web 框架
- [SQLx](https://github.com/launchbadge/sqlx) — 异步数据库驱动
- [jsonwebtoken](https://github.com/Keats/jsonwebtoken) — JWT 实现
- [argon2](https://github.com/RustCrypto/password-hashes) — 密码哈希
- [tokio](https://tokio.rs/) — 异步运行时

## License

MIT
